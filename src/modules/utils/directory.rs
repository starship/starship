/// Truncate a path to only have a set number of path components
///
/// Will truncate a path to only show the last `length` components in a path.
/// If a length of `0` is provided, the path will not be truncated.
/// A value will only be returned if the path has been truncated.
pub fn truncate(dir_string: &str, length: usize) -> Option<String> {
    truncate_with_separators(dir_string, length, &['/'], "/")
}

/// Truncate an OS-native path string using the platform's path separators.
///
/// On Windows, both `/` and `\` are treated as path separators and truncated
/// components are joined with `\`. On other platforms, `/` is used.
pub fn truncate_os_path(dir_string: &str, length: usize) -> Option<String> {
    #[cfg(windows)]
    const SEPARATORS: &[char] = &['/', '\\'];
    #[cfg(not(windows))]
    const SEPARATORS: &[char] = &['/'];

    truncate_with_separators(
        dir_string,
        length,
        SEPARATORS,
        std::path::MAIN_SEPARATOR_STR,
    )
}

/// Truncate a path by splitting on any character in `separators` and joining
/// the last `length` non-empty components with `output_sep`.
///
/// If a length of `0` is provided, or if the path has at most `length`
/// non-empty components, `None` is returned.
pub fn truncate_with_separators(
    dir_string: &str,
    length: usize,
    separators: &[char],
    output_sep: &str,
) -> Option<String> {
    if length == 0 {
        return None;
    }

    let components: Vec<&str> = dir_string
        .split(separators)
        .filter(|component| !component.is_empty())
        .collect();

    if components.len() <= length {
        return None;
    }

    let truncated_components = &components[components.len() - length..];
    Some(truncated_components.join(output_sep))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_smaller_path_than_provided_length() {
        let path = "~/starship";
        let output = truncate(path, 3);
        assert_eq!(output, None);
    }

    #[test]
    fn truncate_same_path_as_provided_length() {
        let path = "~/starship/engines";
        let output = truncate(path, 3);
        assert_eq!(output, None);
    }

    #[test]
    fn truncate_slightly_larger_path_than_provided_length() {
        let path = "~/starship/engines/booster";
        let output = truncate(path, 3);
        assert_eq!(output.as_deref(), Some("starship/engines/booster"));
    }

    #[test]
    fn truncate_larger_path_than_provided_length() {
        let path = "~/starship/engines/booster/rocket";
        let output = truncate(path, 3);
        assert_eq!(output.as_deref(), Some("engines/booster/rocket"));
    }

    #[test]
    fn truncate_same_path_as_provided_length_from_root() {
        let path = "/starship/engines/booster";
        let output = truncate(path, 3);
        assert_eq!(output, None);
    }

    #[test]
    fn truncate_larger_path_than_provided_length_from_root() {
        let path = "/starship/engines/booster/rocket";
        let output = truncate(path, 3);
        assert_eq!(output.as_deref(), Some("engines/booster/rocket"));
    }

    #[test]
    fn truncate_with_windows_separators() {
        let seps = &['/', '\\'];

        assert_eq!(
            truncate_with_separators(r"C:\Users\astronaut\envs\my_env", 1, seps, r"\").as_deref(),
            Some("my_env")
        );
        assert_eq!(
            truncate_with_separators(r"C:\Users\astronaut\envs\my_env", 2, seps, r"\").as_deref(),
            Some(r"envs\my_env")
        );
        assert_eq!(
            truncate_with_separators(r"C:\Users\astronaut\envs\my_env\", 1, seps, r"\").as_deref(),
            Some("my_env")
        );
        assert_eq!(
            truncate_with_separators(r"C:\Users\astronaut/envs/my_env", 2, seps, r"\").as_deref(),
            Some(r"envs\my_env")
        );
        assert_eq!(
            truncate_with_separators(r"\\server\share\conda\my_env", 2, seps, r"\").as_deref(),
            Some(r"conda\my_env")
        );
        assert_eq!(
            truncate_with_separators(r"\\server\share", 2, seps, r"\"),
            None
        );
        assert_eq!(truncate_with_separators(r"C:\my_env", 2, seps, r"\"), None);
        assert_eq!(truncate_with_separators(r"C:\", 1, seps, r"\"), None);
        assert_eq!(
            truncate_with_separators(r"C:\Users\astronaut\envs\my_env", 0, seps, r"\"),
            None
        );
    }

    #[test]
    fn truncate_trailing_slash() {
        assert_eq!(
            truncate("/starship/engines/booster/rocket/", 2).as_deref(),
            Some("booster/rocket")
        );
    }
}
