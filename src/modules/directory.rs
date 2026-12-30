#[cfg(not(target_os = "windows"))]
use super::utils::directory_nix as directory_utils;
#[cfg(target_os = "windows")]
use super::utils::directory_win as directory_utils;
use crate::utils::PathExt as SPathExt;
use indexmap::IndexMap;
use path_slash::{PathBufExt, PathExt};
use regex::{Error, Regex};
use std::borrow::Cow;
use std::iter::FromIterator;
use std::path::{Component, Path, PathBuf};
use unicode_segmentation::UnicodeSegmentation;

use super::{Context, Module};

use super::utils::directory::truncate;
use crate::config::{Either, ModuleConfig};
use crate::configs::directory::{DirectoryConfig, SubstitutionConfig};
use crate::formatter::StringFormatter;

/// Creates a module with the current logical or physical directory
///
/// Will perform path contraction, substitution, and truncation.
///
/// **Contraction**
/// - Paths beginning with the home directory or with a git repo right inside
///   the home directory will be contracted to `~`, or the set `HOME_SYMBOL`
/// - Paths containing a git repo will contract to begin at the repo root
///
/// **Substitution**
/// Paths will undergo user-provided substitutions of substrings
///
/// **Truncation**
/// Paths will be limited in length to `3` path components by default.
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("directory");
    let config: DirectoryConfig = DirectoryConfig::try_load(module.config);

    let home_dir = context
        .get_home()
        .expect("Unable to determine HOME_DIR for user");
    let physical_dir = &context.current_dir;
    let display_dir = if config.use_logical_path {
        &context.logical_dir
    } else {
        &context.current_dir
    };

    log::debug!("Home dir: {home_dir:?}");
    log::debug!("Physical dir: {physical_dir:?}");
    log::debug!("Display dir: {display_dir:?}");

    // Setting either repo root style splits the path around the repo root
    let highlight_repo_root =
        config.repo_root_style.is_some() || config.before_repo_root_style.is_some();

    // Resolve the repository root position at most once per module render,
    // skipping repository discovery when neither contraction nor styling needs it.
    let repo_workdir = if config.truncate_to_repo || highlight_repo_root {
        context
            .get_git_repo()
            .ok()
            .and_then(|r| r.workdir.as_deref())
    } else {
        None
    };
    let repo_is_home = repo_workdir.is_some_and(|root| root == home_dir);
    let truncate_to_repo = config.truncate_to_repo && !repo_is_home;
    let needs_repo_root = truncate_to_repo || highlight_repo_root;
    let repo_root_depth = if needs_repo_root {
        repo_workdir.and_then(|root| find_repo_root_depth(display_dir, root))
    } else {
        None
    };

    let truncation_length = usize::try_from(config.truncation_length).unwrap_or(0);
    let fish_style_pwd_dir_length = usize::try_from(config.fish_style_pwd_dir_length).unwrap_or(0);

    let path_vec = if config.substitutions_empty() {
        let components = parse_path_components(
            display_dir,
            &home_dir,
            config.home_symbol,
            repo_root_depth,
            truncate_to_repo,
        );
        let layout = layout_path(
            &components,
            LayoutOptions {
                truncation_length,
                truncate_to_repo,
                fish_style_pwd_dir_length,
                truncation_symbol: config.truncation_symbol,
            },
        );
        render_layout_parts(&layout, highlight_repo_root)
    } else {
        legacy_substituted_parts(
            display_dir,
            &home_dir,
            &config,
            repo_root_depth,
            repo_is_home,
            highlight_repo_root,
            truncation_length,
        )
    };

    let path_vec = if config.use_os_path_sep {
        path_vec.map(|i| convert_path_sep(&i))
    } else {
        path_vec
    };

    let display_format = if path_vec[0].is_empty() && path_vec[1].is_empty() {
        config.format
    } else {
        config.repo_root_format
    };
    let repo_root_style = config.repo_root_style.unwrap_or(config.style);
    let before_repo_root_style = config.before_repo_root_style.unwrap_or(config.style);

    let parsed = StringFormatter::new(display_format).and_then(|formatter| {
        formatter
            .map_style(|variable| match variable {
                "style" => Some(Ok(config.style)),
                "read_only_style" => Some(Ok(config.read_only_style)),
                "repo_root_style" => Some(Ok(repo_root_style)),
                "before_repo_root_style" => Some(Ok(before_repo_root_style)),
                _ => None,
            })
            .map(|variable| match variable {
                "path" => Some(Ok(path_vec[2].as_str())),
                "before_root_path" => Some(Ok(path_vec[0].as_str())),
                "repo_root" => Some(Ok(path_vec[1].as_str())),
                "read_only" => {
                    if is_readonly_dir(physical_dir) {
                        Some(Ok(config.read_only))
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `directory`:\n{error}");
            return None;
        }
    });

    Some(module)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PathPrefix {
    /// No leading prefix (relative path or omitted prefix).
    None,
    /// Unix filesystem root `/` (does not count as a truncation slot).
    Root,
    /// Contracted home directory symbol, e.g. `~` (counts as 1 truncation slot).
    Home(String),
    /// Windows drive or UNC prefix, e.g. `C:` or `\\server\share` (counts as 1 truncation slot).
    Windows(String),
}

impl PathPrefix {
    fn truncation_slots(&self) -> usize {
        match self {
            Self::Home(_) | Self::Windows(_) => 1,
            Self::None | Self::Root => 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PathComponents {
    prefix: PathPrefix,
    components: Vec<String>,
    repo_root_index: Option<usize>,
    home_is_repo_root: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LayoutOptions<'a> {
    truncation_length: usize,
    truncate_to_repo: bool,
    fish_style_pwd_dir_length: usize,
    truncation_symbol: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LayoutLeading {
    None,
    Prefix(PathPrefix),
    TruncationSymbol(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct LayoutComponent {
    text: String,
    abbreviated: bool,
    is_repo_root: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PathLayout {
    leading: LayoutLeading,
    components: Vec<LayoutComponent>,
    home_is_repo_root: bool,
}

impl PathLayout {
    fn render(&self) -> String {
        let names: Vec<&str> = self.components.iter().map(|c| c.text.as_str()).collect();
        render_leading_and_components(&self.leading, &names)
    }
}

#[cfg(windows)]
fn normalize_windows_prefix(prefix: &str) -> String {
    if let Some(unc) = prefix.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(rest) = prefix.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        prefix.to_string()
    }
}

fn split_raw_path(path: &Path) -> (PathPrefix, Vec<String>) {
    let mut prefix = PathPrefix::None;
    let mut components = Vec::new();
    for component in path.components() {
        match component {
            Component::Prefix(p) => {
                let raw = p.as_os_str().to_string_lossy();
                #[cfg(windows)]
                let normalized = normalize_windows_prefix(&raw);
                #[cfg(not(windows))]
                let normalized = raw.into_owned();
                prefix = PathPrefix::Windows(normalized);
            }
            Component::RootDir => {
                if matches!(prefix, PathPrefix::None) {
                    prefix = PathPrefix::Root;
                }
            }
            Component::CurDir | Component::ParentDir | Component::Normal(_) => {
                components.push(component.as_os_str().to_string_lossy().into_owned());
            }
        }
    }
    (prefix, components)
}

fn parse_path_components(
    display_dir: &Path,
    home_dir: &Path,
    home_symbol: &str,
    repo_root_depth: Option<usize>,
    truncate_to_repo: bool,
) -> PathComponents {
    if display_dir.normalised_starts_with(home_dir) {
        let home_components = if display_dir.normalised_equals(home_dir) {
            Vec::new()
        } else {
            let sub_path = display_dir
                .without_prefix()
                .strip_prefix(home_dir.without_prefix())
                .unwrap_or(display_dir);
            split_raw_path(sub_path).1
        };

        if let Some(depth) = repo_root_depth {
            if depth < home_components.len() {
                let repo_root_index = Some(home_components.len() - 1 - depth);
                return PathComponents {
                    prefix: PathPrefix::Home(home_symbol.to_string()),
                    components: home_components,
                    repo_root_index,
                    home_is_repo_root: false,
                };
            }
            if truncate_to_repo && depth > home_components.len() {
                let (prefix, components) = split_raw_path(display_dir);
                let repo_root_index = components.len().checked_sub(depth + 1);
                return PathComponents {
                    prefix,
                    components,
                    repo_root_index,
                    home_is_repo_root: false,
                };
            }
        }

        return PathComponents {
            prefix: PathPrefix::Home(home_symbol.to_string()),
            home_is_repo_root: repo_root_depth == Some(home_components.len()),
            components: home_components,
            repo_root_index: None,
        };
    }

    let (prefix, components) = split_raw_path(display_dir);
    let repo_root_index = repo_root_depth.and_then(|depth| components.len().checked_sub(depth + 1));
    PathComponents {
        prefix,
        components,
        repo_root_index,
        home_is_repo_root: false,
    }
}

fn abbreviate_component(word: &str, pwd_dir_length: usize) -> String {
    let graphemes: Vec<&str> = UnicodeSegmentation::graphemes(word, true).collect();
    if graphemes.len() <= pwd_dir_length {
        word.to_string()
    } else if word.starts_with('.') {
        graphemes[..=pwd_dir_length].concat()
    } else {
        graphemes[..pwd_dir_length].concat()
    }
}

fn layout_path(input: &PathComponents, opts: LayoutOptions<'_>) -> PathLayout {
    let n = input.components.len();
    let repo_start = if opts.truncate_to_repo {
        input.repo_root_index
    } else {
        None
    };

    let (is_truncated, full_start) = if let Some(root_idx) = repo_start {
        let repo_len = n - root_idx;
        let full_start = if opts.truncation_length > 0 && repo_len > opts.truncation_length {
            n - opts.truncation_length
        } else {
            root_idx
        };
        (true, full_start)
    } else {
        let total_slots = input.prefix.truncation_slots() + n;
        if opts.truncation_length > 0 && total_slots > opts.truncation_length {
            let full_start = n - opts.truncation_length.min(n);
            (true, full_start)
        } else {
            (false, 0)
        }
    };

    let prefix_leading = match &input.prefix {
        PathPrefix::None => LayoutLeading::None,
        prefix => LayoutLeading::Prefix(prefix.clone()),
    };

    if !is_truncated {
        let components = input
            .components
            .iter()
            .enumerate()
            .map(|(idx, text)| LayoutComponent {
                text: text.clone(),
                abbreviated: false,
                is_repo_root: input.repo_root_index == Some(idx),
            })
            .collect();
        return PathLayout {
            leading: prefix_leading,
            components,
            home_is_repo_root: input.home_is_repo_root,
        };
    }

    if opts.fish_style_pwd_dir_length > 0 {
        let (leading, start) = match repo_start {
            Some(root_idx) => (LayoutLeading::None, root_idx),
            None => (prefix_leading, 0),
        };
        let mut components = Vec::with_capacity(n - start);
        for (offset, text) in input.components[start..full_start].iter().enumerate() {
            let idx = start + offset;
            components.push(LayoutComponent {
                text: abbreviate_component(text, opts.fish_style_pwd_dir_length),
                abbreviated: true,
                is_repo_root: input.repo_root_index == Some(idx),
            });
        }
        for (offset, text) in input.components[full_start..].iter().enumerate() {
            let idx = full_start + offset;
            components.push(LayoutComponent {
                text: text.clone(),
                abbreviated: false,
                is_repo_root: input.repo_root_index == Some(idx),
            });
        }
        return PathLayout {
            leading,
            components,
            home_is_repo_root: input.home_is_repo_root,
        };
    }

    let leading = if opts.truncation_symbol.is_empty() {
        LayoutLeading::None
    } else {
        LayoutLeading::TruncationSymbol(opts.truncation_symbol.to_string())
    };
    let components = input.components[full_start..]
        .iter()
        .enumerate()
        .map(|(offset, text)| {
            let idx = full_start + offset;
            LayoutComponent {
                text: text.clone(),
                abbreviated: false,
                is_repo_root: input.repo_root_index == Some(idx),
            }
        })
        .collect();
    PathLayout {
        leading,
        components,
        home_is_repo_root: input.home_is_repo_root,
    }
}

fn render_leading_and_components(leading: &LayoutLeading, components: &[&str]) -> String {
    let joined = components.join("/");
    match leading {
        LayoutLeading::None | LayoutLeading::Prefix(PathPrefix::None) => joined,
        LayoutLeading::Prefix(PathPrefix::Root) => format!("/{joined}"),
        LayoutLeading::Prefix(PathPrefix::Home(sym)) => {
            if joined.is_empty() {
                sym.clone()
            } else {
                format!("{sym}/{joined}")
            }
        }
        LayoutLeading::Prefix(PathPrefix::Windows(prefix)) => format!("{prefix}/{joined}"),
        LayoutLeading::TruncationSymbol(sym) => format!("{sym}{joined}"),
    }
}

fn render_layout_parts(layout: &PathLayout, highlight_repo_root: bool) -> [String; 3] {
    if highlight_repo_root
        && layout.home_is_repo_root
        && let LayoutLeading::Prefix(PathPrefix::Home(sym)) = &layout.leading
    {
        let after_root = layout
            .components
            .iter()
            .map(|c| format!("/{}", c.text))
            .collect();
        return [String::new(), sym.clone(), after_root];
    }

    let root_pos = if highlight_repo_root {
        layout.components.iter().position(|c| c.is_repo_root)
    } else {
        None
    };

    let Some(root_pos) = root_pos else {
        return [String::new(), String::new(), layout.render()];
    };

    let before_root = if root_pos == 0 {
        match &layout.leading {
            LayoutLeading::None | LayoutLeading::Prefix(PathPrefix::None) => String::new(),
            LayoutLeading::Prefix(PathPrefix::Root) => "/".to_string(),
            LayoutLeading::Prefix(PathPrefix::Home(sym)) => format!("{sym}/"),
            LayoutLeading::Prefix(PathPrefix::Windows(prefix)) => format!("{prefix}/"),
            LayoutLeading::TruncationSymbol(sym) => sym.clone(),
        }
    } else {
        let before_names: Vec<&str> = layout.components[..root_pos]
            .iter()
            .map(|c| c.text.as_str())
            .collect();
        format!(
            "{}/",
            render_leading_and_components(&layout.leading, &before_names)
        )
    };

    let root = layout.components[root_pos].text.clone();

    let after_root = if root_pos + 1 == layout.components.len() {
        String::new()
    } else {
        let after_names: Vec<&str> = layout.components[root_pos + 1..]
            .iter()
            .map(|c| c.text.as_str())
            .collect();
        format!("/{}", after_names.join("/"))
    };

    [before_root, root, after_root]
}

/// Whole-path substitution pipeline used when substitution rules are configured.
fn legacy_substituted_parts(
    display_dir: &Path,
    home_dir: &Path,
    config: &DirectoryConfig<'_>,
    repo_root_depth: Option<usize>,
    repo_is_home: bool,
    highlight_repo_root: bool,
    truncation_length: usize,
) -> [String; 3] {
    let repo_contracted =
        repo_root_depth.and_then(|depth| contract_repo_path_at_depth(display_dir, depth));

    let dir_string = if config.truncate_to_repo && !repo_is_home {
        repo_contracted.clone()
    } else {
        None
    };

    let mut is_truncated = dir_string.is_some();

    let dir_string = dir_string
        .unwrap_or_else(|| contract_path(display_dir, home_dir, config.home_symbol).to_string());

    #[cfg(windows)]
    let dir_string = remove_extended_path_prefix(dir_string);

    let dir_string = match substitute_path(dir_string.clone(), &config.substitutions) {
        Ok(result) => result,
        Err(err) => {
            log::warn!("Invalid regex in directory substitutions: {err}");
            dir_string
        }
    };

    let dir_string = if let Some(truncated) = truncate(&dir_string, truncation_length) {
        is_truncated = true;
        truncated
    } else {
        dir_string
    };

    let prefix = if is_truncated {
        String::from(config.truncation_symbol)
    } else {
        String::new()
    };

    // The repo root can only be split off if the path still ends with the repo path.
    let highlight_repo_root = highlight_repo_root
        && repo_contracted
            .as_ref()
            .is_some_and(|path| dir_string.ends_with(path));

    let split_at_repo_root =
        repo_contracted
            .filter(|_| highlight_repo_root)
            .and_then(|contracted_path| {
                let repo_path_vec: Vec<&str> = contracted_path.split('/').collect();
                let after_repo_root = contracted_path.replacen(repo_path_vec[0], "", 1);
                let num_segments_after_root = after_repo_root.split('/').count();

                (truncation_length == 0 || (num_segments_after_root - 1) < truncation_length).then(
                    || {
                        [
                            before_root_dir(&dir_string, &contracted_path).to_string(),
                            repo_path_vec[0].to_string(),
                            after_repo_root,
                        ]
                    },
                )
            });

    match split_at_repo_root {
        Some([before_root, root, after_root]) => [prefix + &before_root, root, after_root],
        None => [String::new(), String::new(), prefix + dir_string.as_str()],
    }
}

#[cfg(windows)]
fn remove_extended_path_prefix(path: String) -> String {
    fn try_trim_prefix<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
        if !s.starts_with(prefix) {
            return None;
        }
        Some(&s[prefix.len()..])
    }
    // Trim any Windows extended-path prefix from the display path
    if let Some(unc) = try_trim_prefix(&path, r"\\?\UNC\") {
        return format!(r"\\{unc}");
    }
    if let Some(p) = try_trim_prefix(&path, r"\\?\") {
        return p.to_string();
    }
    path
}

fn is_readonly_dir(path: &Path) -> bool {
    match directory_utils::is_write_allowed(path) {
        Ok(res) => !res,
        Err(e) => {
            log::debug!("Failed to determine read only status of directory '{path:?}': {e}");
            false
        }
    }
}

/// Contract the root component of a path
///
/// Replaces the `top_level_path` in a given `full_path` with the provided
/// `top_level_replacement`.
fn contract_path<'a>(
    full_path: &'a Path,
    top_level_path: &'a Path,
    top_level_replacement: &'a str,
) -> Cow<'a, str> {
    if !full_path.normalised_starts_with(top_level_path) {
        return full_path.to_slash_lossy();
    }

    if full_path.normalised_equals(top_level_path) {
        return Cow::from(top_level_replacement);
    }

    // Because we've done a normalised path comparison above
    // we can safely ignore the Prefix components when doing this
    // strip_prefix operation.
    let sub_path = full_path
        .without_prefix()
        .strip_prefix(top_level_path.without_prefix())
        .unwrap_or(full_path);

    Cow::from(format!(
        "{replacement}{separator}{path}",
        replacement = top_level_replacement,
        separator = "/",
        path = sub_path.to_slash_lossy()
    ))
}

/// Find the repository root's depth from the end of `display_dir` by walking
/// ancestors and comparing their real paths.
///
/// Returns `Some(0)` when `display_dir` itself resolves to `repo_workdir`,
/// `Some(1)` for its direct child, etc., or `None` if no ancestor matches.
fn find_repo_root_depth(display_dir: &Path, repo_workdir: &Path) -> Option<usize> {
    let top_level_real_path = real_path(repo_workdir);
    // Walk ancestors to preserve the logical path in `display_dir`.
    // Stripping `top_level_real_path` from the canonical path would lose symlink aliases.
    for (depth, ancestor) in display_dir.ancestors().enumerate() {
        if real_path(ancestor) == top_level_real_path {
            return Some(depth);
        }
    }
    None
}

/// Build the repository-contracted slash path (e.g. `"repo/src"`) from `display_dir`
/// using the depth returned by `find_repo_root_depth`.
fn contract_repo_path_at_depth(display_dir: &Path, depth: usize) -> Option<String> {
    let components: Vec<_> = display_dir.components().collect();
    let root_idx = components.len().checked_sub(depth + 1)?;
    let repo_name = components[root_idx].as_os_str().to_string_lossy();

    if depth == 0 {
        return Some(repo_name.into_owned());
    }

    let path = PathBuf::from_iter(&components[root_idx + 1..]);
    Some(format!(
        "{repo_name}{separator}{path}",
        repo_name = repo_name,
        separator = "/",
        path = path.to_slash_lossy()
    ))
}

fn real_path<P: AsRef<Path>>(path: P) -> PathBuf {
    let path = path.as_ref();
    let mut buf = PathBuf::new();
    for component in path.components() {
        let next = buf.join(component);
        if let Ok(realpath) = next.read_link() {
            if realpath.is_absolute() {
                buf = realpath;
            } else {
                buf.push(realpath);
            }
        } else {
            buf = next;
        }
    }
    buf.canonicalize().unwrap_or_else(|_| path.into())
}

/// Perform a list of string substitutions on the path
///
/// Given a list of (from, to) pairs, this will perform the string
/// substitutions, in order, on the path. Any non-pair of strings is ignored.
fn substitute_path(
    dir_string: String,
    substitutions: &Either<Vec<SubstitutionConfig>, IndexMap<String, &str>>,
) -> Result<String, Error> {
    let substitutions: &Vec<SubstitutionConfig> = match substitutions {
        Either::First(vec) => vec,
        Either::Second(table) => &table
            .iter()
            .map(|(from, to)| SubstitutionConfig {
                from: String::from(from),
                to,
                regex: false,
            })
            .collect(),
    };

    let mut substituted_dir = dir_string;

    for substitution in substitutions {
        if substitution.regex {
            let re = Regex::new(substitution.from.as_str())?;
            substituted_dir = re
                .replace(substituted_dir.as_str(), substitution.to)
                .to_string()
        } else {
            substituted_dir = substituted_dir.replace(substitution.from.as_str(), substitution.to)
        }
    }
    Ok(substituted_dir)
}

/// Convert the path separators in `path` to the OS specific path separators.
fn convert_path_sep(path: &str) -> String {
    PathBuf::from_slash(path).to_string_lossy().into_owned()
}

/// Get the path before the git repo root by trim the most right repo name.
fn before_root_dir<'a>(path: &'a str, repo: &'a str) -> &'a str {
    match path.rsplit_once(repo) {
        Some((a, _)) => a,
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Either::First;
    use crate::test::ModuleRenderer;
    use crate::utils::create_command;
    use crate::utils::home_dir;
    use nu_ansi_term::Color;
    #[cfg(not(target_os = "windows"))]
    use std::os::unix::fs::symlink;
    #[cfg(target_os = "windows")]
    use std::os::windows::fs::symlink_dir as symlink;
    use std::path::Path;
    use std::{fs, io};
    use tempfile::TempDir;

    #[test]
    fn contract_home_directory() {
        let full_path = Path::new("/Users/astronaut/schematics/rocket");
        let home = Path::new("/Users/astronaut");

        let output = contract_path(full_path, home, "~");
        assert_eq!(output, "~/schematics/rocket");
    }

    #[test]
    fn contract_repo_directory() -> io::Result<()> {
        let tmp_dir = TempDir::new_in(home_dir().unwrap().as_path())?;
        let repo_dir = tmp_dir.path().join("dev").join("rocket-controls");
        let src_dir = repo_dir.join("src");
        fs::create_dir_all(&src_dir)?;
        init_repo(&repo_dir)?;

        let src_variations = [src_dir.clone(), dunce::canonicalize(src_dir).unwrap()];
        let repo_variations = [repo_dir.clone(), dunce::canonicalize(repo_dir).unwrap()];
        for src_dir in &src_variations {
            for repo_dir in &repo_variations {
                let output = find_repo_root_depth(src_dir, repo_dir)
                    .and_then(|depth| contract_repo_path_at_depth(src_dir, depth));
                assert_eq!(output, Some("rocket-controls/src".to_string()));
            }
        }

        tmp_dir.close()
    }

    #[test]
    #[cfg(windows)]
    fn contract_windows_style_home_directory() {
        let path_variations = [
            r"\\?\C:\Users\astronaut\schematics\rocket",
            r"C:\Users\astronaut\schematics\rocket",
        ];
        let home_path_variations = [r"\\?\C:\Users\astronaut", r"C:\Users\astronaut"];
        for path in &path_variations {
            for home_path in &home_path_variations {
                let path = Path::new(path);
                let home_path = Path::new(home_path);

                let output = contract_path(path, home_path, "~");
                assert_eq!(output, "~/schematics/rocket");
            }
        }
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn contract_windows_style_repo_directory() {
        let full_path = Path::new("C:\\Users\\astronaut\\dev\\rocket-controls\\src");
        let repo_root = Path::new("C:\\Users\\astronaut\\dev\\rocket-controls");

        let output = contract_path(full_path, repo_root, "rocket-controls");
        assert_eq!(output, "rocket-controls/src");
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn contract_windows_style_no_top_level_directory() {
        let full_path = Path::new("C:\\Some\\Other\\Path");
        let top_level_path = Path::new("C:\\Users\\astronaut");

        let output = contract_path(full_path, top_level_path, "~");
        assert_eq!(output, "C:/Some/Other/Path");
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn contract_windows_style_root_directory() {
        let full_path = Path::new("C:\\");
        let top_level_path = Path::new("C:\\Users\\astronaut");

        let output = contract_path(full_path, top_level_path, "~");
        assert_eq!(output, "C:/");
    }

    #[test]
    fn substitute_prefix_and_middle() {
        let full_path = "/absolute/path/foo/bar/baz";
        let substitutions = First(vec![
            SubstitutionConfig {
                from: "/absolute/path".to_string(),
                to: "",
                regex: false,
            },
            SubstitutionConfig {
                from: "/bar/".to_string(),
                to: "/",
                regex: false,
            },
        ]);
        let output = substitute_path(full_path.to_string(), &substitutions).unwrap();
        assert_eq!(output, "/foo/baz");
    }

    fn abbreviate_path(pwd_dir_length: usize, path: &Path) -> String {
        let mut out = String::new();
        for component in path.components() {
            match component {
                Component::Prefix(p) => {
                    let s = p.as_os_str().to_string_lossy();
                    let s = s.strip_prefix(r"\\?\").unwrap_or(&s);
                    out.push_str(s);
                }
                Component::RootDir => out.push('/'),
                Component::CurDir | Component::ParentDir | Component::Normal(_) => {
                    if !out.is_empty() && !out.ends_with('/') {
                        out.push('/');
                    }
                    let word = component.as_os_str().to_string_lossy();
                    let graphemes: Vec<&str> =
                        UnicodeSegmentation::graphemes(&*word, true).collect();
                    if graphemes.len() <= pwd_dir_length {
                        out.push_str(&word);
                    } else if word.starts_with('.') {
                        out.push_str(&graphemes[..=pwd_dir_length].concat());
                    } else {
                        out.push_str(&graphemes[..pwd_dir_length].concat());
                    }
                }
            }
        }
        out
    }

    fn synthetic_layout(
        prefix: PathPrefix,
        components: &[&str],
        repo_root_index: Option<usize>,
        opts: LayoutOptions<'_>,
    ) -> PathLayout {
        let input = PathComponents {
            prefix,
            components: components.iter().map(|s| (*s).to_string()).collect(),
            repo_root_index,
            home_is_repo_root: false,
        };
        layout_path(&input, opts)
    }

    #[test]
    fn layout_exact_truncation_limits() {
        let cases = [
            // (prefix, components, truncation_length, truncation_symbol, expected)
            (PathPrefix::Root, vec!["a", "b", "c"], 0, "…/", "/a/b/c"),
            (PathPrefix::Root, vec!["a", "b", "c"], 4, "…/", "/a/b/c"),
            (PathPrefix::Root, vec!["a", "b", "c"], 3, "…/", "/a/b/c"),
            (PathPrefix::Root, vec!["a", "b", "c"], 2, "…/", "…/b/c"),
            (
                PathPrefix::Home("~".into()),
                vec!["a", "b"],
                3,
                "…/",
                "~/a/b",
            ),
            (
                PathPrefix::Home("~".into()),
                vec!["a", "b", "c"],
                3,
                "…/",
                "…/a/b/c",
            ),
            (PathPrefix::Home("~".into()), vec![], 1, "…/", "~"),
            (PathPrefix::Root, vec![], 1, "…/", "/"),
        ];

        for (prefix, components, truncation_length, truncation_symbol, expected) in cases {
            let layout = synthetic_layout(
                prefix,
                &components,
                None,
                LayoutOptions {
                    truncation_length,
                    truncate_to_repo: false,
                    fish_style_pwd_dir_length: 0,
                    truncation_symbol,
                },
            );
            assert_eq!(layout.render(), expected);
        }
    }

    #[test]
    fn layout_fish_style_cases() {
        let cases = [
            // Home-contracted with normal and dot-prefixed dirs
            (
                PathPrefix::Home("~".into()),
                vec!["starship", "engines", "booster", "rocket"],
                3,
                1,
                "~/s/engines/booster/rocket",
            ),
            (
                PathPrefix::Home("~".into()),
                vec![".starship", "engines", "booster", "rocket"],
                3,
                1,
                "~/.s/engines/booster/rocket",
            ),
            (
                PathPrefix::Home("~".into()),
                vec![".a", ".", "leaf"],
                1,
                1,
                "~/.a/./leaf",
            ),
            // Root-anchored with 1- and 2-char abbreviation
            (
                PathPrefix::Root,
                vec!["absolute", "Path", "not", "in_a", "repo", "but_nested"],
                2,
                1,
                "/a/P/n/i/repo/but_nested",
            ),
            (
                PathPrefix::Root,
                vec!["absolute", "Path", "not", "in_a", "repo", "but_nested"],
                2,
                2,
                "/ab/Pa/no/in/repo/but_nested",
            ),
            // Repeated directory names
            (
                PathPrefix::Root,
                vec!["alpha", "alpha", "alpha"],
                1,
                1,
                "/a/a/alpha",
            ),
            (
                PathPrefix::Home("~".into()),
                vec!["starship", "tmp", "C++", "C++", "C++"],
                1,
                1,
                "~/s/t/C/C/C++",
            ),
            // Multi-code-point Unicode graphemes
            (
                PathPrefix::Home("~".into()),
                vec!["starship", "tmp", "目录", "a̐éö̲", "目录"],
                1,
                1,
                "~/s/t/目/a̐/目录",
            ),
            // Multi-grapheme home symbol is kept distinct and never abbreviated
            (
                PathPrefix::Home("HOME".into()),
                vec!["projects", "starship"],
                1,
                1,
                "HOME/p/starship",
            ),
        ];

        for (prefix, components, truncation_length, fish_len, expected) in cases {
            let layout = synthetic_layout(
                prefix,
                &components,
                None,
                LayoutOptions {
                    truncation_length,
                    truncate_to_repo: false,
                    fish_style_pwd_dir_length: fish_len,
                    truncation_symbol: "",
                },
            );
            assert_eq!(layout.render(), expected);
        }
    }

    #[test]
    fn layout_windows_drive_and_unc_prefixes() {
        let drive_root = synthetic_layout(
            PathPrefix::Windows("C:".into()),
            &[],
            None,
            LayoutOptions {
                truncation_length: 1,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 0,
                truncation_symbol: "…/",
            },
        );
        assert_eq!(drive_root.render(), "C:/");

        let drive_not_truncated = synthetic_layout(
            PathPrefix::Windows("C:".into()),
            &["temp"],
            None,
            LayoutOptions {
                truncation_length: 2,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 0,
                truncation_symbol: "…/",
            },
        );
        assert_eq!(drive_not_truncated.render(), "C:/temp");

        let drive_truncated = synthetic_layout(
            PathPrefix::Windows("C:".into()),
            &["temp"],
            None,
            LayoutOptions {
                truncation_length: 1,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 0,
                truncation_symbol: "…/",
            },
        );
        assert_eq!(drive_truncated.render(), "…/temp");

        let drive_fish = synthetic_layout(
            PathPrefix::Windows("D:".into()),
            &["Projects", "Web", "App", "src"],
            None,
            LayoutOptions {
                truncation_length: 2,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 1,
                truncation_symbol: "",
            },
        );
        assert_eq!(drive_fish.render(), "D:/P/W/App/src");

        let unc_full = synthetic_layout(
            PathPrefix::Windows(r"\\server\share".into()),
            &["a", "b", "c"],
            None,
            LayoutOptions {
                truncation_length: 0,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 0,
                truncation_symbol: "",
            },
        );
        assert_eq!(unc_full.render(), r"\\server\share/a/b/c");

        let unc_fish = synthetic_layout(
            PathPrefix::Windows(r"\\server\share".into()),
            &["alpha", "beta", "gamma"],
            None,
            LayoutOptions {
                truncation_length: 1,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 1,
                truncation_symbol: "",
            },
        );
        assert_eq!(unc_fish.render(), r"\\server\share/a/b/gamma");
    }

    #[test]
    fn layout_fish_mode_truncates_to_repo() {
        // With truncate_to_repo = true and fish mode, ancestors above the repo are omitted.
        let within_limit = synthetic_layout(
            PathPrefix::Home("~".into()),
            &["projects", "above", "starship", "src", "modules"],
            Some(2),
            LayoutOptions {
                truncation_length: 5,
                truncate_to_repo: true,
                fish_style_pwd_dir_length: 1,
                truncation_symbol: "",
            },
        );
        assert_eq!(within_limit.render(), "starship/src/modules");
        assert!(!within_limit.components[0].abbreviated);
        assert!(within_limit.components[0].is_repo_root);

        // When deeper than truncation_length inside the repo, only components from the repo root
        // onwards are abbreviated (#7086).
        let deeper_than_limit = synthetic_layout(
            PathPrefix::Root,
            &["tmp", "foo", "bar", "baz", "quox", "quzz"],
            Some(2),
            LayoutOptions {
                truncation_length: 1,
                truncate_to_repo: true,
                fish_style_pwd_dir_length: 1,
                truncation_symbol: "",
            },
        );
        assert_eq!(deeper_than_limit.render(), "b/b/q/quzz");
        assert!(deeper_than_limit.components[0].abbreviated);
        assert!(deeper_than_limit.components[0].is_repo_root);
        assert!(!deeper_than_limit.components[3].abbreviated);

        // With truncate_to_repo = false, ancestors above the repo are preserved and abbreviated.
        let keep_ancestors = synthetic_layout(
            PathPrefix::Home("~".into()),
            &["projects", "above", "starship", "src", "modules"],
            Some(2),
            LayoutOptions {
                truncation_length: 2,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 1,
                truncation_symbol: "",
            },
        );
        assert_eq!(keep_ancestors.render(), "~/p/a/s/src/modules");
        assert!(keep_ancestors.components[2].abbreviated);
        assert!(keep_ancestors.components[2].is_repo_root);
    }

    #[test]
    fn fish_style_repeated_directory_names_via_renderer() {
        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 1
                fish_style_pwd_dir_length = 1
                use_os_path_sep = false
            })
            .path("/alpha/alpha/alpha")
            .collect();
        let expected = Some(format!("{} ", Color::Cyan.bold().paint("/a/a/alpha")));

        assert_eq!(expected, actual);
    }

    #[test]
    fn layout_highlights_root_across_truncation_boundaries() {
        let input = PathComponents {
            prefix: PathPrefix::Home("~".into()),
            components: vec![
                "projects".into(),
                "starship".into(),
                "src".into(),
                "modules".into(),
                "directory".into(),
            ],
            repo_root_index: Some(1),
            home_is_repo_root: false,
        };

        // Root after boundary (visible, full)
        let full = layout_path(
            &input,
            LayoutOptions {
                truncation_length: 4,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 0,
                truncation_symbol: "…/",
            },
        );
        assert_eq!(
            render_layout_parts(&full, true),
            [
                "…/".to_string(),
                "starship".to_string(),
                "/src/modules/directory".to_string()
            ]
        );

        // Root at boundary (visible, full, with ancestor before it)
        let with_before = layout_path(
            &input,
            LayoutOptions {
                truncation_length: 5,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 0,
                truncation_symbol: "…/",
            },
        );
        assert_eq!(
            render_layout_parts(&with_before, true),
            [
                "…/projects/".to_string(),
                "starship".to_string(),
                "/src/modules/directory".to_string()
            ]
        );

        // Root before boundary without fish mode -> hidden, falls back to unsplit format
        let hidden = layout_path(
            &input,
            LayoutOptions {
                truncation_length: 3,
                truncate_to_repo: true,
                fish_style_pwd_dir_length: 0,
                truncation_symbol: "…/",
            },
        );
        assert_eq!(
            render_layout_parts(&hidden, true),
            [
                String::new(),
                String::new(),
                "…/src/modules/directory".to_string()
            ]
        );

        // Root before boundary with fish mode + truncate_to_repo = true ->
        // ancestors above repo omitted, root visible and abbreviated, still highlighted
        let abbreviated = layout_path(
            &input,
            LayoutOptions {
                truncation_length: 2,
                truncate_to_repo: true,
                fish_style_pwd_dir_length: 1,
                truncation_symbol: "",
            },
        );
        let parts = render_layout_parts(&abbreviated, true);
        assert_eq!(
            parts,
            [
                String::new(),
                "s".to_string(),
                "/s/modules/directory".to_string()
            ]
        );
        assert_eq!(parts.concat(), abbreviated.render());

        // Root before boundary with fish mode + truncate_to_repo = false ->
        // ancestors above repo preserved and abbreviated, root highlighted
        let abbreviated_with_before = layout_path(
            &input,
            LayoutOptions {
                truncation_length: 2,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 1,
                truncation_symbol: "",
            },
        );
        let parts = render_layout_parts(&abbreviated_with_before, true);
        assert_eq!(
            parts,
            [
                "~/p/".to_string(),
                "s".to_string(),
                "/s/modules/directory".to_string()
            ]
        );
        assert_eq!(parts.concat(), abbreviated_with_before.render());
    }

    #[test]
    fn layout_repeated_names_highlight_only_actual_root() {
        let components = ["starship", "starship", "src"];

        let outer_root = synthetic_layout(
            PathPrefix::Root,
            &components,
            Some(0),
            LayoutOptions {
                truncation_length: 0,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 0,
                truncation_symbol: "",
            },
        );
        assert_eq!(
            render_layout_parts(&outer_root, true),
            [
                "/".to_string(),
                "starship".to_string(),
                "/starship/src".to_string()
            ]
        );

        let inner_root = synthetic_layout(
            PathPrefix::Root,
            &components,
            Some(1),
            LayoutOptions {
                truncation_length: 0,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 0,
                truncation_symbol: "",
            },
        );
        assert_eq!(
            render_layout_parts(&inner_root, true),
            [
                "/starship/".to_string(),
                "starship".to_string(),
                "/src".to_string()
            ]
        );

        // Same with fish-style abbreviation: only the true root component is split out
        let outer_abbreviated = synthetic_layout(
            PathPrefix::Root,
            &components,
            Some(0),
            LayoutOptions {
                truncation_length: 1,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 1,
                truncation_symbol: "",
            },
        );
        assert_eq!(
            render_layout_parts(&outer_abbreviated, true),
            ["/".to_string(), "s".to_string(), "/s/src".to_string()]
        );

        let inner_abbreviated = synthetic_layout(
            PathPrefix::Root,
            &components,
            Some(1),
            LayoutOptions {
                truncation_length: 1,
                truncate_to_repo: false,
                fish_style_pwd_dir_length: 1,
                truncation_symbol: "",
            },
        );
        assert_eq!(
            render_layout_parts(&inner_abbreviated, true),
            ["/s/".to_string(), "s".to_string(), "/src".to_string()]
        );
    }

    #[test]
    fn layout_highlighting_preserves_visible_text_for_all_prefixes() {
        let prefixes = [
            PathPrefix::None,
            PathPrefix::Root,
            PathPrefix::Home("~".into()),
            PathPrefix::Windows("C:".into()),
            PathPrefix::Windows(r"\\server\share".into()),
        ];

        for prefix in prefixes {
            for root_idx in 0..4 {
                for truncation_length in [0, 1, 2, 3, 5] {
                    for fish_len in [0, 1, 2] {
                        for truncate_to_repo in [false, true] {
                            let layout = synthetic_layout(
                                prefix.clone(),
                                &["above", "starship", "src", "lib"],
                                Some(root_idx),
                                LayoutOptions {
                                    truncation_length,
                                    truncate_to_repo,
                                    fish_style_pwd_dir_length: fish_len,
                                    truncation_symbol: "…/",
                                },
                            );
                            let full = layout.render();
                            let split = render_layout_parts(&layout, true).concat();
                            assert_eq!(split, full);
                        }
                    }
                }
            }
        }
    }

    fn init_repo(path: &Path) -> io::Result<()> {
        create_command("git")?
            .args(["init"])
            .current_dir(path)
            .output()
            .map(|_| ())
    }

    fn make_known_tempdir(root: &Path) -> io::Result<(TempDir, String)> {
        fs::create_dir_all(root)?;
        let dir = TempDir::new_in(root)?;
        // the .to_string_lossy().to_string() here looks weird but is required
        // to convert it from a Cow.
        let path = dir
            .path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        Ok((dir, path))
    }

    #[cfg(not(target_os = "windows"))]
    mod linux {
        use super::*;

        #[test]
        #[ignore]
        fn symlinked_subdirectory_git_repo_out_of_tree() -> io::Result<()> {
            let tmp_dir = TempDir::new_in(home_dir().unwrap().as_path())?;
            let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
            let src_dir = repo_dir.join("src/meters/fuel-gauge");
            let symlink_dir = tmp_dir.path().join("fuel-gauge");
            fs::create_dir_all(&src_dir)?;
            init_repo(&repo_dir)?;
            symlink(&src_dir, &symlink_dir)?;

            let actual = ModuleRenderer::new("directory")
                .env("HOME", tmp_dir.path().to_str().unwrap())
                .path(symlink_dir)
                .collect();
            let expected = Some(format!("{} ", Color::Cyan.bold().paint("~/fuel-gauge")));

            assert_eq!(expected, actual);

            tmp_dir.close()
        }

        #[test]
        #[ignore]
        fn highlight_git_root_dir_symlinked_out_of_tree() -> io::Result<()> {
            // Same shape as above, but with repo_root_style set, which is what
            // selects the contracting branch. The symlink resolves into the repo
            // without sharing a prefix with it, so there is no contracted form,
            // and that used to abandon the module and print nothing at all.
            let tmp_dir = TempDir::new_in(home_dir().unwrap().as_path())?;
            let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
            let src_dir = repo_dir.join("src/meters/fuel-gauge");
            let symlink_dir = tmp_dir.path().join("fuel-gauge");
            fs::create_dir_all(&src_dir)?;
            init_repo(&repo_dir)?;
            symlink(&src_dir, &symlink_dir)?;

            let actual = ModuleRenderer::new("directory")
                .config(toml::toml! {
                    [directory]
                    repo_root_style = "bold red"
                })
                .env("HOME", tmp_dir.path().to_str().unwrap())
                .path(symlink_dir)
                .collect();
            let expected = Some(format!("{} ", Color::Cyan.bold().paint("~/fuel-gauge")));

            assert_eq!(expected, actual);

            tmp_dir.close()
        }

        #[test]
        #[ignore]
        fn git_repo_in_home_directory_truncate_to_repo_true() -> io::Result<()> {
            let tmp_dir = TempDir::new_in(home_dir().unwrap().as_path())?;
            let dir = tmp_dir.path().join("src/fuel-gauge");
            fs::create_dir_all(&dir)?;
            init_repo(tmp_dir.path())?;

            let actual = ModuleRenderer::new("directory")
                .config(toml::toml! {
                    [directory]
                    // `truncate_to_repo = true` should attempt to display the truncated path
                    truncate_to_repo = true
                    truncation_length = 5
                })
                .path(dir)
                .env("HOME", tmp_dir.path().to_str().unwrap())
                .collect();
            let expected = Some(format!("{} ", Color::Cyan.bold().paint("~/src/fuel-gauge")));

            assert_eq!(expected, actual);

            tmp_dir.close()
        }

        #[test]
        #[ignore]
        fn directory_in_root() {
            let actual = ModuleRenderer::new("directory").path("/etc").collect();
            let expected = Some(format!(
                "{}{} ",
                Color::Cyan.bold().paint("/etc"),
                Color::Red.normal().paint("🔒")
            ));

            assert_eq!(expected, actual);
        }
    }

    #[test]
    fn home_directory_default_home_symbol() {
        let actual = ModuleRenderer::new("directory")
            .path(home_dir().unwrap())
            .collect();
        let expected = Some(format!("{} ", Color::Cyan.bold().paint("~")));

        assert_eq!(expected, actual);
    }

    #[test]
    fn home_directory_custom_home_symbol() {
        let actual = ModuleRenderer::new("directory")
            .path(home_dir().unwrap())
            .config(toml::toml! {
                [directory]
                home_symbol = "🚀"
            })
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep("🚀"))
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn home_directory_custom_home_symbol_subdirectories() {
        let actual = ModuleRenderer::new("directory")
            .path(home_dir().unwrap().join("path/subpath"))
            .config(toml::toml! {
                [directory]
                home_symbol = "🚀"
            })
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("🚀/path/subpath"))
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn substituted_truncated_path() {
        let actual = ModuleRenderer::new("directory")
            .path("/some/long/network/path/workspace/a/b/c/dev")
            .config(toml::toml! {
                [directory]
                truncation_length = 4
                [directory.substitutions]
                "/some/long/network/path" = "/some/net"
                "a/b/c" = "d"
            })
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("net/workspace/d/dev"))
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn substitution_order() {
        let actual = ModuleRenderer::new("directory")
            .path("/path/to/sub")
            .config(toml::toml! {
                [directory.substitutions]
                "/path/to/sub" = "/correct/order"
                "/to/sub" = "/wrong/order"
            })
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep("/correct/order"))
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn strange_substitution() {
        let strange_sub = "/\\/;,!";
        let actual = ModuleRenderer::new("directory")
            .path("/foo/bar/regular/path")
            .config(toml::toml! {
                [directory]
                truncation_length = 0
                fish_style_pwd_dir_length = 2 // Overridden by substitutions
                [directory.substitutions]
                "regular" = strange_sub
            })
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep(&format!("/foo/bar/{strange_sub}/path")))
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn regex_substitution() {
        let actual = ModuleRenderer::new("directory")
            .path("/var/log")
            .config(toml::toml! {
                [directory]
                format = "[$path]($style)"
                substitutions = [
                    { from = "~/Documents", to = "docs"},
                    { from = "^/", to = "<root>/", regex = true},
                    { from = "/", to = " | "},
                    { from = "^<root>", to = "/", regex = true},
                ]
            })
            .collect();
        let expected = Some(format!(
            "{}",
            Color::Cyan.bold().paint(convert_path_sep("/ | var | log"))
        ));

        assert_eq!(expected, actual);

        let actual = ModuleRenderer::new("directory")
            .path("~/Documents/var/log")
            .config(toml::toml! {
                [directory]
                format = "[$path]($style)"
                substitutions = [
                    { from = "~/Documents", to = "docs"},
                    { from = "^/", to = "<root>/", regex = true},
                    { from = "/", to = " | "},
                    { from = "^<root>", to = "/", regex = true},
                ]
            })
            .collect();
        let expected = Some(format!(
            "{}",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("docs | var | log"))
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn bad_regex_substitution_leaves_path_untouched() {
        let path = "/var/log";
        let actual = ModuleRenderer::new("directory")
            .path(path)
            .config(toml::toml! {
                [directory]
                format = "[$path]($style)"
                substitutions = [
                    { from = "~/Documents", to = "docs"},
                    { from = "(^/", to = "<home>/", regex = true},
                ]
            })
            .collect();
        let expected = Some(format!(
            "{}",
            Color::Cyan.bold().paint(convert_path_sep(path))
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn directory_in_home() -> io::Result<()> {
        let (tmp_dir, name) = make_known_tempdir(home_dir().unwrap().as_path())?;
        let dir = tmp_dir.path().join("starship");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory").path(dir).collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep(&format!("~/{name}/starship")))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn truncated_directory_in_home() -> io::Result<()> {
        let (tmp_dir, name) = make_known_tempdir(home_dir().unwrap().as_path())?;
        let dir = tmp_dir.path().join("engine/schematics");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory").path(dir).collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep(&format!("{name}/engine/schematics")))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn fish_directory_in_home() -> io::Result<()> {
        let (tmp_dir, name) = make_known_tempdir(home_dir().unwrap().as_path())?;
        let dir = tmp_dir.path().join("starship/schematics");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 1
                fish_style_pwd_dir_length = 2
            })
            .path(&dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep(&format!(
                "~/{}/st/schematics",
                name.split_at(3).0
            )))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn root_directory() {
        // Note: We have disable the read_only settings here due to false positives when running
        // the tests on Windows as a non-admin.
        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                read_only = ""
                read_only_style = ""
            })
            .path("/")
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep("/"))
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn truncated_directory_in_root() -> io::Result<()> {
        let (tmp_dir, name) = make_known_tempdir(Path::new("/tmp"))?;
        let dir = tmp_dir.path().join("thrusters/rocket");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory").path(dir).collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep(&format!("{name}/thrusters/rocket")))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn truncated_directory_config_large() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let dir = tmp_dir.path().join("thrusters/rocket");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 100
            })
            .path(&dir)
            .collect();
        let dir_str = dir.to_slash_lossy().to_string();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep(
                &truncate(&dir_str, 100).unwrap_or(dir_str)
            ))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn fish_style_directory_config_large() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let dir = tmp_dir.path().join("thrusters/rocket");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 1
                fish_style_pwd_dir_length = 100
            })
            .path(&dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep(&abbreviate_path(100, &dir)))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn truncated_directory_config_small() -> io::Result<()> {
        let (tmp_dir, name) = make_known_tempdir(Path::new("/tmp"))?;
        let dir = tmp_dir.path().join("rocket");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 2
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep(&format!("{name}/rocket")))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn fish_directory_config_small() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let dir = tmp_dir.path().join("thrusters/rocket");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 2
                fish_style_pwd_dir_length = 1
            })
            .path(&dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep(&format!(
                "{}/thrusters/rocket",
                abbreviate_path(1, tmp_dir.path())
            )))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn git_repo_root() -> io::Result<()> {
        let tmp_dir = TempDir::new()?;
        let repo_dir = tmp_dir.path().join("rocket-controls");
        fs::create_dir(&repo_dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory").path(repo_dir).collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("rocket-controls"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn directory_in_git_repo() -> io::Result<()> {
        let tmp_dir = TempDir::new()?;
        let repo_dir = tmp_dir.path().join("rocket-controls");
        let dir = repo_dir.join("src");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory").path(dir).collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("rocket-controls/src"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn truncated_directory_in_git_repo() -> io::Result<()> {
        let tmp_dir = TempDir::new()?;
        let repo_dir = tmp_dir.path().join("rocket-controls");
        let dir = repo_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory").path(dir).collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("src/meters/fuel-gauge"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn directory_in_git_repo_truncate_to_repo_false() -> io::Result<()> {
        let tmp_dir = TempDir::new()?;
        let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
        let dir = repo_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                // Don't truncate the path at all.
                truncation_length = 5
                truncate_to_repo = false
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep(
                "above-repo/rocket-controls/src/meters/fuel-gauge"
            ))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn fish_path_directory_in_git_repo_truncate_to_repo_false() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
        let dir = repo_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                // Don't truncate the path at all.
                truncation_length = 5
                truncate_to_repo = false
                fish_style_pwd_dir_length = 1
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep(&format!(
                "{}/above-repo/rocket-controls/src/meters/fuel-gauge",
                abbreviate_path(1, tmp_dir.path())
            )))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn fish_path_directory_in_git_repo_truncate_to_repo_true() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
        let dir = repo_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                // `truncate_to_repo = true` should display the truncated path
                truncation_length = 5
                truncate_to_repo = true
                fish_style_pwd_dir_length = 1
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("rocket-controls/src/meters/fuel-gauge"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn fish_path_directory_in_git_repo_truncate_to_repo_true_abbreviates_inside_repo()
    -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("foo").join("bar");
        let dir = repo_dir.join("baz/quox/quzz");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 1
                truncate_to_repo = true
                fish_style_pwd_dir_length = 1
                use_os_path_sep = false
            })
            .path(&dir)
            .collect();
        let expected = Some(format!("{} ", Color::Cyan.bold().paint("b/b/q/quzz")));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn directory_in_git_repo_truncate_to_repo_true() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
        let dir = repo_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                // `truncate_to_repo = true` should display the truncated path
                truncation_length = 5
                truncate_to_repo = true
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("rocket-controls/src/meters/fuel-gauge"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn symlinked_git_repo_root() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("rocket-controls");
        let symlink_dir = tmp_dir.path().join("rocket-controls-symlink");
        fs::create_dir(&repo_dir)?;
        init_repo(&repo_dir).unwrap();
        symlink(&repo_dir, &symlink_dir)?;

        let actual = ModuleRenderer::new("directory").path(symlink_dir).collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("rocket-controls-symlink"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn directory_in_symlinked_git_repo() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("rocket-controls");
        let src_dir = repo_dir.join("src");
        let symlink_dir = tmp_dir.path().join("rocket-controls-symlink");
        let symlink_src_dir = symlink_dir.join("src");
        fs::create_dir_all(src_dir)?;
        init_repo(&repo_dir).unwrap();
        symlink(&repo_dir, &symlink_dir)?;

        let actual = ModuleRenderer::new("directory")
            .path(symlink_src_dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("rocket-controls-symlink/src"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn truncated_directory_in_symlinked_git_repo() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("rocket-controls");
        let src_dir = repo_dir.join("src/meters/fuel-gauge");
        let symlink_dir = tmp_dir.path().join("rocket-controls-symlink");
        let symlink_src_dir = symlink_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(src_dir)?;
        init_repo(&repo_dir).unwrap();
        symlink(&repo_dir, &symlink_dir)?;

        let actual = ModuleRenderer::new("directory")
            .path(symlink_src_dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("src/meters/fuel-gauge"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn directory_in_symlinked_git_repo_truncate_to_repo_false() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
        let src_dir = repo_dir.join("src/meters/fuel-gauge");
        let symlink_dir = tmp_dir
            .path()
            .join("above-repo")
            .join("rocket-controls-symlink");
        let symlink_src_dir = symlink_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(src_dir)?;
        init_repo(&repo_dir).unwrap();
        symlink(&repo_dir, &symlink_dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                // Don't truncate the path at all.
                truncation_length = 5
                truncate_to_repo = false
            })
            .path(symlink_src_dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep(
                "above-repo/rocket-controls-symlink/src/meters/fuel-gauge"
            ))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn fish_path_directory_in_symlinked_git_repo_truncate_to_repo_false() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
        let src_dir = repo_dir.join("src/meters/fuel-gauge");
        let symlink_dir = tmp_dir
            .path()
            .join("above-repo")
            .join("rocket-controls-symlink");
        let symlink_src_dir = symlink_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(src_dir)?;
        init_repo(&repo_dir).unwrap();
        symlink(&repo_dir, &symlink_dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                // Don't truncate the path at all.
                truncation_length = 5
                truncate_to_repo = false
                fish_style_pwd_dir_length = 1
            })
            .path(symlink_src_dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep(&format!(
                "{}/above-repo/rocket-controls-symlink/src/meters/fuel-gauge",
                abbreviate_path(1, tmp_dir.path())
            )))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn fish_path_directory_in_symlinked_git_repo_truncate_to_repo_true() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
        let src_dir = repo_dir.join("src/meters/fuel-gauge");
        let symlink_dir = tmp_dir
            .path()
            .join("above-repo")
            .join("rocket-controls-symlink");
        let symlink_src_dir = symlink_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(src_dir)?;
        init_repo(&repo_dir).unwrap();
        symlink(&repo_dir, &symlink_dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                // `truncate_to_repo = true` should display the truncated path
                truncation_length = 5
                truncate_to_repo = true
                fish_style_pwd_dir_length = 1
            })
            .path(symlink_src_dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep(
                "rocket-controls-symlink/src/meters/fuel-gauge"
            ))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn truncate_to_repo_inside_symlinked_parent() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let real_parent = tmp_dir.path().join("real-parent");
        let repo_dir = real_parent.join("my_repo");
        let src_dir = repo_dir.join("src");
        let symlink_parent = tmp_dir.path().join("Dev");
        let symlink_src_dir = symlink_parent.join("my_repo").join("src");
        fs::create_dir_all(&src_dir)?;
        init_repo(&repo_dir)?;
        symlink(&real_parent, &symlink_parent)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncate_to_repo = true
                use_os_path_sep = false
            })
            .path(&symlink_src_dir)
            .collect();
        let expected = Some(format!("{} ", Color::Cyan.bold().paint("my_repo/src")));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn home_directory_as_git_repo_with_repo_root_format() -> io::Result<()> {
        let (renderer, tmp_dir) = ModuleRenderer::new_with_home("directory")?;
        let home = dunce::canonicalize(tmp_dir.path())?;
        let config_dir = home.join(".config");
        fs::create_dir_all(&config_dir)?;
        init_repo(&home)?;

        // Home is the git repo root: repo_root_format should not duplicate the path
        // or populate $before_root_path (#4024). The home symbol is the repo root.
        let actual_truncated = renderer
            .config(toml::toml! {
                [directory]
                truncate_to_repo = true
                format = "[$path]($style) "
                repo_root_format = "[$before_root_path]($style)[$repo_root]($repo_root_style)[$path]($style) "
                repo_root_style = "bold yellow"
                use_os_path_sep = false
            })
            .path(&config_dir)
            .collect();
        let expected_truncated = Some(format!(
            "{}{}~{} ",
            Color::Cyan.bold().prefix(),
            Color::Yellow.prefix(),
            Color::Cyan.paint("/.config")
        ));
        assert_eq!(expected_truncated, actual_truncated);

        let actual_home = ModuleRenderer::new("directory")
            .env("HOME", home.to_str().unwrap())
            .config(toml::toml! {
                [directory]
                repo_root_style = "bold yellow"
            })
            .path(&home)
            .collect();
        let expected_home = Some(format!(
            "{}{}~{} ",
            Color::Cyan.bold().prefix(),
            Color::Yellow.prefix(),
            Color::Cyan.paint("")
        ));
        assert_eq!(expected_home, actual_home);

        let actual_fish = ModuleRenderer::new("directory")
            .env("HOME", home.to_str().unwrap())
            .config(toml::toml! {
                [directory]
                truncate_to_repo = false
                fish_style_pwd_dir_length = 2
                format = "[ $path ]($style)"
                repo_root_format = "[ $before_root_path]($style)[$repo_root]($repo_root_style)[$path ]($style)"
                repo_root_style = "bold yellow"
                use_os_path_sep = false
            })
            .path(&config_dir)
            .collect();
        let expected_fish = Some(format!(
            "{} {}~{}",
            Color::Cyan.bold().prefix(),
            Color::Yellow.prefix(),
            Color::Cyan.paint("/.config ")
        ));
        assert_eq!(expected_fish, actual_fish);

        let actual_substituted = ModuleRenderer::new("directory")
            .env("HOME", home.to_str().unwrap())
            .config(toml::toml! {
                [directory]
                repo_root_style = "bold yellow"
                use_os_path_sep = false
                [directory.substitutions]
                ".config" = "cfg"
            })
            .path(&config_dir)
            .collect();
        let expected_substituted = Some(format!("{} ", Color::Cyan.bold().paint("~/cfg")));
        assert_eq!(expected_substituted, actual_substituted);

        tmp_dir.close()
    }

    #[test]
    fn symlinked_home_directory_as_git_repo() -> io::Result<()> {
        let tmp_dir = TempDir::new()?;
        let real_home = dunce::canonicalize(tmp_dir.path())?.join("real-home");
        let home = tmp_dir.path().join("home");
        fs::create_dir_all(real_home.join("src"))?;
        init_repo(&real_home)?;
        symlink(&real_home, &home)?;

        let actual = ModuleRenderer::new("directory")
            .env("HOME", home.to_str().unwrap())
            .config(toml::toml! {
                [directory]
                truncate_to_repo = true
                repo_root_style = "bold red"
                use_os_path_sep = false
            })
            .path(real_home.join("src"))
            .logical_path(home.join("src"))
            .collect();
        let expected = Some(format!(
            "{}{}~{} ",
            Color::Cyan.bold().prefix(),
            Color::Red.prefix(),
            Color::Cyan.paint("/src")
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn symlink_in_home_directory_to_home_git_repo() -> io::Result<()> {
        let (renderer, tmp_dir) = ModuleRenderer::new_with_home("directory")?;
        let home = dunce::canonicalize(tmp_dir.path())?;
        let projects_dir = home.join("projects");
        fs::create_dir_all(home.join("src"))?;
        fs::create_dir_all(&projects_dir)?;
        init_repo(&home)?;
        symlink(&home, projects_dir.join("dotfiles"))?;

        // The repo root is where the logical path enters the repo, not the home symbol.
        let actual = renderer
            .config(toml::toml! {
                [directory]
                repo_root_style = "bold red"
                use_os_path_sep = false
            })
            .path(home.join("src"))
            .logical_path(projects_dir.join("dotfiles/src"))
            .collect();
        let expected = Some(format!(
            "{}projects/{}dotfiles{} ",
            Color::Cyan.bold().prefix(),
            Color::Red.prefix(),
            Color::Cyan.paint("/src")
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn home_directory_as_git_repo_inside_symlinked_parent() -> io::Result<()> {
        let tmp_dir = TempDir::new()?;
        let real_parent = dunce::canonicalize(tmp_dir.path())?.join("real-parent");
        let home = real_parent.join("home");
        let symlink_parent = tmp_dir.path().join("Dev");
        fs::create_dir_all(home.join("src"))?;
        init_repo(&home)?;
        symlink(&real_parent, &symlink_parent)?;

        // A repo root style splits the path but must not truncate it to the repo.
        let actual = ModuleRenderer::new("directory")
            .env("HOME", home.to_str().unwrap())
            .config(toml::toml! {
                [directory]
                truncate_to_repo = true
                repo_root_style = "bold red"
                use_os_path_sep = false
            })
            .path(home.join("src"))
            .logical_path(symlink_parent.join("home/src"))
            .collect();
        let expected = Some(format!(
            "{}Dev/{}home{} ",
            Color::Cyan.bold().prefix(),
            Color::Red.prefix(),
            Color::Cyan.paint("/src")
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn directory_in_symlinked_git_repo_truncate_to_repo_true() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above-repo").join("rocket-controls");
        let src_dir = repo_dir.join("src/meters/fuel-gauge");
        let symlink_dir = tmp_dir
            .path()
            .join("above-repo")
            .join("rocket-controls-symlink");
        let symlink_src_dir = symlink_dir.join("src/meters/fuel-gauge");
        fs::create_dir_all(src_dir)?;
        init_repo(&repo_dir).unwrap();
        symlink(&repo_dir, &symlink_dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                // `truncate_to_repo = true` should display the truncated path
                truncation_length = 5
                truncate_to_repo = true
            })
            .path(symlink_src_dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep(
                "rocket-controls-symlink/src/meters/fuel-gauge"
            ))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[ignore]
    fn symlinked_directory_in_git_repo() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("rocket-controls");
        let dir = repo_dir.join("src");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();
        symlink(&dir, repo_dir.join("src/loop"))?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                // `truncate_to_repo = true` should display the truncated path
                truncation_length = 5
                truncate_to_repo = true
            })
            .path(repo_dir.join("src/loop/loop"))
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("rocket-controls/src/loop/loop"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn truncation_symbol_truncated_root() {
        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 3
                truncation_symbol = "…/"
            })
            .path(Path::new("/a/four/element/path"))
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("…/four/element/path"))
        ));
        assert_eq!(expected, actual);
    }

    #[test]
    fn truncation_symbol_not_truncated_root() {
        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 4
                truncation_symbol = "…/"
            })
            .path(Path::new("/a/four/element/path"))
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("/a/four/element/path"))
        ));
        assert_eq!(expected, actual);
    }

    #[test]
    fn truncation_symbol_truncated_home() -> io::Result<()> {
        let (tmp_dir, name) = make_known_tempdir(home_dir().unwrap().as_path())?;
        let dir = tmp_dir.path().join("a/subpath");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 3
                truncation_symbol = "…/"
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep(&format!("…/{name}/a/subpath")))
        ));
        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn truncation_symbol_not_truncated_home() -> io::Result<()> {
        let (tmp_dir, name) = make_known_tempdir(home_dir().unwrap().as_path())?;
        let dir = tmp_dir.path().join("a/subpath");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncate_to_repo = false // Necessary if homedir is a git repo
                truncation_length = 4
                truncation_symbol = "…/"
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep(&format!("~/{name}/a/subpath")))
        ));
        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn truncation_symbol_truncated_in_repo() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above").join("repo");
        let dir = repo_dir.join("src/sub/path");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 3
                truncation_symbol = "…/"
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep("…/src/sub/path"))
        ));
        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn truncation_symbol_not_truncated_in_repo() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above").join("repo");
        let dir = repo_dir.join("src/sub/path");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 5
                truncation_symbol = "…/"
                truncate_to_repo = true
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("…/repo/src/sub/path"))
        ));
        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn truncation_symbol_windows_root_not_truncated() {
        let dir = Path::new("C:\\temp");
        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 2
                truncation_symbol = "…/"
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep("C:/temp"))
        ));
        assert_eq!(expected, actual);
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn truncation_symbol_windows_root_truncated() {
        let dir = Path::new("C:\\temp");
        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 1
                truncation_symbol = "…/"
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep("…/temp"))
        ));
        assert_eq!(expected, actual);
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn truncation_symbol_windows_root_truncated_backslash() {
        let dir = Path::new("C:\\temp");
        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 1
                truncation_symbol = r"…\"
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(convert_path_sep("…\\temp"))
        ));
        assert_eq!(expected, actual);
    }

    #[test]
    fn use_logical_path_true_should_render_logical_dir_path() -> io::Result<()> {
        let tmp_dir = TempDir::new()?;
        let path = tmp_dir.path().join("src/meters/fuel-gauge");
        fs::create_dir_all(&path)?;
        let logical_path = "Logical:/fuel-gauge";

        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("Logical:/fuel-gauge"))
        ));

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                use_logical_path = true
                truncation_length = 3
            })
            .path(path)
            .logical_path(logical_path)
            .collect();

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn use_logical_path_false_should_render_current_dir_path() -> io::Result<()> {
        let tmp_dir = TempDir::new()?;
        let path = tmp_dir.path().join("src/meters/fuel-gauge");
        fs::create_dir_all(&path)?;
        let logical_path = "Logical:/fuel-gauge";

        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("src/meters/fuel-gauge"))
        ));

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                use_logical_path = false
                truncation_length = 3
            })
            .path(path)
            .logical_path(logical_path) // logical_path should be ignored
            .collect();

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    #[cfg(windows)]
    fn windows_trims_extended_path_prefix() {
        // Under Windows, path canonicalization returns the paths using extended-path prefixes `\\?\`
        // We expect this prefix to be trimmed before being rendered.
        let sys32_path = Path::new(r"\\?\C:\Windows\System32");

        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep("C:/Windows/System32"))
        ));

        // Note: We have disable the read_only settings here due to false positives when running
        // the tests on Windows as a non-admin.
        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                use_logical_path = false
                truncation_length = 0
                read_only = ""
                read_only_style = ""
            })
            .path(sys32_path)
            .collect();

        assert_eq!(expected, actual);
    }

    #[test]
    #[cfg(windows)]
    fn windows_trims_extended_unc_path_prefix() {
        // Under Windows, path canonicalization may return UNC paths using extended-path prefixes `\\?\UNC\`
        // We expect this prefix to be trimmed before being rendered.
        let unc_path = Path::new(r"\\?\UNC\server\share\a\b\c");

        // NOTE: path-slash doesn't convert slashes which are part of path prefixes under Windows,
        // which is why the first part of this string still includes backslashes
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint(convert_path_sep(r"\\server\share/a/b/c"))
        ));

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                use_logical_path = false
                truncation_length = 0
            })
            .path(unc_path)
            .collect();

        assert_eq!(expected, actual);
    }

    #[test]
    fn highlight_git_root_dir() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above").join("repo");
        let dir = repo_dir.join("src/sub/path");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 5
                truncate_to_repo = true
                repo_root_style = "bold red"
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{}{}repo{} ",
            Color::Cyan.bold().prefix(),
            Color::Red.prefix(),
            Color::Cyan.paint(convert_path_sep("/src/sub/path"))
        ));
        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn highlight_symlinked_git_repo_root_displays_alias_once() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("rocket-controls");
        let src_dir = repo_dir.join("src");
        let symlink_dir = tmp_dir.path().join("rocket-controls-symlink");
        let symlink_src_dir = symlink_dir.join("src");
        fs::create_dir_all(&src_dir)?;
        init_repo(&repo_dir)?;
        symlink(&repo_dir, &symlink_dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncate_to_repo = true
                repo_root_style = "bold red"
            })
            .path(&symlink_src_dir)
            .collect();
        let expected = Some(format!(
            "{}{}rocket-controls-symlink{} ",
            Color::Cyan.bold().prefix(),
            Color::Red.prefix(),
            Color::Cyan.paint(convert_path_sep("/src"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn highlight_symlinked_git_repo_root_physical_mode() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("rocket-controls");
        let src_dir = repo_dir.join("src");
        let symlink_dir = tmp_dir.path().join("rocket-controls-symlink");
        let symlink_src_dir = symlink_dir.join("src");
        fs::create_dir_all(&src_dir)?;
        init_repo(&repo_dir)?;
        symlink(&repo_dir, &symlink_dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                use_logical_path = false
                truncate_to_repo = true
                repo_root_style = "bold red"
            })
            .path(&src_dir)
            .logical_path(&symlink_src_dir)
            .collect();
        let expected = Some(format!(
            "{}{}rocket-controls{} ",
            Color::Cyan.bold().prefix(),
            Color::Red.prefix(),
            Color::Cyan.paint(convert_path_sep("/src"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn highlight_git_root_dir_config_change() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above").join("repo");
        let dir = repo_dir.join("src/sub/path");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 5
                truncation_symbol = "…/"
                truncate_to_repo = false
                repo_root_style = "green"
                before_repo_root_style = "blue"
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{}{}{}repo{} ",
            Color::Blue.prefix(),
            convert_path_sep("…/above/"),
            Color::Green.prefix(),
            Color::Cyan.bold().paint(convert_path_sep("/src/sub/path"))
        ));
        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn highlight_git_root_dir_before_repo_root_style_only() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above").join("repo");
        let dir = repo_dir.join("src/sub/path");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 5
                truncation_symbol = "…/"
                truncate_to_repo = false
                before_repo_root_style = "blue"
            })
            .path(dir)
            .collect();
        // repo_root_style falls back to style, so the root and the rest of the
        // path share one style
        let expected = Some(format!(
            "{}{}{} ",
            Color::Blue.prefix(),
            convert_path_sep("…/above/"),
            Color::Cyan
                .bold()
                .paint(convert_path_sep("repo/src/sub/path"))
        ));
        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn highlight_abbreviated_git_root_dir_in_fish_mode() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above").join("starship");
        let dir = repo_dir.join("src/modules/directory");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir)?;

        let tmp_prefix = abbreviate_path(1, tmp_dir.path());

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 2
                truncate_to_repo = true
                fish_style_pwd_dir_length = 1
                before_repo_root_style = "blue"
                repo_root_style = "bold red"
                use_os_path_sep = false
            })
            .path(&dir)
            .collect();
        let expected = Some(format!(
            "{}{}s{} ",
            Color::Blue.prefix(),
            Color::Red.bold().prefix(),
            Color::Cyan.paint("/s/modules/directory")
        ));
        assert_eq!(expected, actual);

        // With truncate_to_repo = false, abbreviated ancestors above the repo stay visible
        // and use before_repo_root_style.
        let actual_with_before = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 2
                truncate_to_repo = false
                fish_style_pwd_dir_length = 1
                before_repo_root_style = "blue"
                repo_root_style = "bold red"
                use_os_path_sep = false
            })
            .path(&dir)
            .collect();
        let expected_with_before = Some(format!(
            "{}{tmp_prefix}/a/{}s{} ",
            Color::Blue.prefix(),
            Color::Red.bold().prefix(),
            Color::Cyan.paint("/s/modules/directory")
        ));
        assert_eq!(expected_with_before, actual_with_before);

        // Changing styles alone must preserve the exact visible path text.
        let unstyled_root = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 2
                truncate_to_repo = true
                fish_style_pwd_dir_length = 1
                use_os_path_sep = false
            })
            .path(&dir)
            .collect();
        let expected_plain = Some(format!(
            "{} ",
            Color::Cyan.bold().paint("s/s/modules/directory")
        ));
        assert_eq!(expected_plain, unstyled_root);

        tmp_dir.close()
    }

    #[test]
    fn hidden_git_root_does_not_trigger_repo_root_format() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above").join("starship");
        let dir = repo_dir.join("src/modules/directory");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 2
                truncation_symbol = "…/"
                truncate_to_repo = true
                repo_root_style = "bold red"
                format = "PLAIN:[$path]($style) "
                repo_root_format = "REPO:[$before_root_path]($before_repo_root_style)[$repo_root]($repo_root_style)[$path]($style) "
                use_os_path_sep = false
            })
            .path(&dir)
            .collect();
        let expected = Some(format!(
            "PLAIN:{} ",
            Color::Cyan.bold().paint("…/modules/directory")
        ));
        assert_eq!(expected, actual);

        tmp_dir.close()
    }

    #[test]
    fn highlight_git_root_dir_with_same_named_child() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("starship");
        let dir = repo_dir.join("starship/src");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 5
                truncate_to_repo = true
                repo_root_style = "bold red"
                use_os_path_sep = false
            })
            .path(&dir)
            .collect();
        let expected = Some(format!(
            "{}{}starship{} ",
            Color::Cyan.bold().prefix(),
            Color::Red.prefix(),
            Color::Cyan.paint("/starship/src")
        ));
        assert_eq!(expected, actual);

        tmp_dir.close()
    }

    #[test]
    fn highlight_git_root_dir_zero_truncation_length() -> io::Result<()> {
        let (tmp_dir, _) = make_known_tempdir(Path::new("/tmp"))?;
        let repo_dir = tmp_dir.path().join("above").join("repo");
        let dir = repo_dir.join("src/sub/path");
        fs::create_dir_all(&dir)?;
        init_repo(&repo_dir).unwrap();

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                truncation_length = 0
                truncate_to_repo = false
                repo_root_style = "green"
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{}{}repo{} ",
            Color::Cyan.bold().paint(convert_path_sep(
                tmp_dir.path().join("above/").to_str().unwrap()
            )),
            Color::Green.prefix(),
            Color::Cyan.bold().paint(convert_path_sep("/src/sub/path"))
        ));
        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    // sample for invalid unicode from https://doc.rust-lang.org/std/ffi/struct.OsStr.html#method.to_string_lossy
    #[cfg(any(unix, target_os = "redox"))]
    fn invalid_path() -> PathBuf {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        // Here, the values 0x66 and 0x6f correspond to 'f' and 'o'
        // respectively. The value 0x80 is a lone continuation byte, invalid
        // in a UTF-8 sequence.
        let source = [0x66, 0x6f, 0x80, 0x6f];
        let os_str = OsStr::from_bytes(&source[..]);

        PathBuf::from(os_str)
    }

    #[cfg(windows)]
    fn invalid_path() -> PathBuf {
        use std::ffi::OsString;
        use std::os::windows::prelude::*;

        // Here the values 0x0066 and 0x006f correspond to 'f' and 'o'
        // respectively. The value 0xD800 is a lone surrogate half, invalid
        // in a UTF-16 sequence.
        let source = [0x0066, 0x006f, 0xD800, 0x006f];
        let os_string = OsString::from_wide(&source[..]);

        PathBuf::from(os_string)
    }

    #[test]
    #[cfg(any(unix, windows, target_os = "redox"))]
    fn invalid_unicode() {
        let path = invalid_path();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(path.to_string_lossy())
        ));

        let actual = ModuleRenderer::new("directory").path(path).collect();

        assert_eq!(expected, actual);
    }

    #[test]
    fn use_os_path_sep_false() -> io::Result<()> {
        let (tmp_dir, name) = make_known_tempdir(home_dir().unwrap().as_path())?;
        let dir = tmp_dir.path().join("starship");
        fs::create_dir_all(&dir)?;

        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                use_os_path_sep = false
            })
            .path(dir)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan.bold().paint(format!("~/{name}/starship"))
        ));

        assert_eq!(expected, actual);
        tmp_dir.close()
    }

    #[test]
    fn parent_and_sub_git_repo_are_in_same_name_folder() {
        assert_eq!(
            before_root_dir("~/user/gitrepo/gitrepo", "gitrepo"),
            "~/user/gitrepo/".to_string()
        );

        assert_eq!(
            before_root_dir("~/user/gitrepo-diff/gitrepo", "gitrepo"),
            "~/user/gitrepo-diff/".to_string()
        );

        assert_eq!(
            before_root_dir("~/user/gitrepo-diff/gitrepo", "aaa"),
            "~/user/gitrepo-diff/gitrepo".to_string()
        );
    }

    #[test]
    fn a_directory_name_shows_rather_than_performs_its_controls() {
        let hostile = PathBuf::from("/tmp/evil\x1b]52;c;SGk=\x07dir\x1b[2Jname");
        let actual = ModuleRenderer::new("directory")
            .config(toml::toml! {
                [directory]
                use_os_path_sep = false
            })
            .path(hostile)
            .collect();
        let expected = Some(format!(
            "{} ",
            Color::Cyan
                .bold()
                .paint("/tmp/evil^[]52;c;SGk=^Gdir^[[2Jname")
        ));

        assert_eq!(expected, actual);
    }
}
