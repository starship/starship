# Directory

The `directory` module shows the path to your current directory, truncated to
three parent folders. Your directory will also be truncated to the root of the
git repo that you're currently in.

When using the `fish_style_pwd_dir_length` option, instead of hiding the path that is
truncated, you will see a shortened name of each directory based on the number
you enable for the option.

For example, given `~/Dev/Nix/nixpkgs/pkgs` where `nixpkgs` is the repo root,
and the option set to `1`. You will now see `~/D/N/nixpkgs/pkgs`, whereas before
it would have been `nixpkgs/pkgs`.

### Options

| Option                   | Default                                                                                                                      | Description                                                                                                |
| ------------------------ | ---------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `truncation_length`      | `3`                                                                                                                          | The number of parent folders that the current directory should be truncated to.                            |
| `truncate_to_repo`       | `true`                                                                                                                       | Whether or not to truncate to the root of the git repo that you're currently in.                           |
| `format`                 | `'[$path]($style)[$read_only]($read_only_style) '`                                                                           | The format for the module.                                                                                 |
| `style`                  | `'bold cyan'`                                                                                                                | The style for the module.                                                                                  |
| `disabled`               | `false`                                                                                                                      | Disables the `directory` module.                                                                           |
| `read_only`              | `'🔒'`                                                                                                                       | The symbol indicating current directory is read only.                                                      |
| `read_only_style`        | `'red'`                                                                                                                      | The style for the read only symbol.                                                                        |
| `truncation_symbol`      | `''`                                                                                                                         | The symbol to prefix to truncated paths. eg: '…/'                                                          |
| `before_repo_root_style` |                                                                                                                              | The style for the path segment above the root of the git repo. The default value is equivalent to `style`. |
| `repo_root_style`        |                                                                                                                              | The style for the root of the git repo. The default value is equivalent to `style`.                        |
| `repo_root_format`       | `'[$before_root_path]($before_repo_root_style)[$repo_root]($repo_root_style)[$path]($style)[$read_only]($read_only_style) '` | The format of a git repo when `before_repo_root_style` or `repo_root_style` is defined.                    |
| `home_symbol`            | `'~'`                                                                                                                        | The symbol indicating home directory.                                                                      |
| `separator`              | OS default                                                                                                                   | String between directories, e.g. `" ❯ "`. Use `""` to join names directly.                                 |

With `separator = " ❯ "`, `~/work/src` becomes `~ ❯ work ❯ src` and `/var/log` becomes `/var ❯ log`. The filesystem root and the inside of a UNC prefix stay intact. The truncation symbol is literal, so include any desired spacing or separator in it, for example `truncation_symbol = "… ❯ "`.

When migrating from v1, remove `use_os_path_sep = true` to keep native separators or replace `use_os_path_sep = false` with `separator = "/"`.

<details>
<summary>This module has a few advanced configuration options that control how the directory is displayed.</summary>

| Advanced Option             | Default | Description                                                                                                                                                            |
| --------------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `substitutions`             |         | An Array or table of substitutions to be made to the path.                                                                                                             |
| `fish_style_pwd_dir_length` | `0`     | The number of characters to use when applying fish shell pwd path logic.                                                                                               |
| `use_logical_path`          | `true`  | If `true` render the logical path sourced from the shell via `PWD` or `--logical-path`. If `false` instead render the physical filesystem path with symlinks resolved. |

`substitutions` allows you to define ordered text replacements applied **after** contraction, truncation, and `fish_style_pwd_dir_length` abbreviation. Substitutions work alongside `fish_style_pwd_dir_length` and repository root highlighting (`repo_root_style` / `before_repo_root_style`).

Each rule runs in order on the visible path (or independently on each non-empty region `before_root_path`, `repo_root`, and `path` when repository root styling is active):

- Literal rules (`regex = false`, the default) replace all occurrences within each region.
- Regex rules (`regex = true`) use [Rust's regular expressions](https://docs.rs/regex/latest/regex/#syntax) and replace all matches within each region, supporting capture expansion (`$1`, `${name}`, etc.).
- Replacement text is never re-parsed as a path, so inserting `/` does not change which directories fit within `truncation_length`.

It takes an array of the following key/value pairs:

| Value   | Type    | Description                              |
| ------- | ------- | ---------------------------------------- |
| `from`  | String  | The value to substitute                  |
| `to`    | String  | The replacement for that value, if found |
| `regex` | Boolean | (Optional) Whether `from` is a regex     |

Substitutions see the rendered separator (the OS default unless `separator` is set), and replacement text stays literal.

For example, the following configuration displays `~/work/src` as `~ ❯ project`:

```toml
[directory]
separator = " ❯ "
substitutions = [
  { from = "work ❯ src$", to = "project", regex = true },
]
```

The table syntax also works for literal rules (without regular expressions):

```toml
[directory.substitutions]
"Documents" = "󰈙 "
"Downloads" = " "
```

Because substitutions run **after** `fish_style_pwd_dir_length`, a rule sees the already-abbreviated path. For example, if `/Documents/src` is abbreviated to `/D/src` (`truncation_length = 1`, `fish_style_pwd_dir_length = 1`), a rule for `"Documents"` will not match, whereas a rule for `"/D/"` or `"D"` will.

#### Migrating `substitutions` from v1

In v1, substitutions ran on the entire path before truncation and disabled `fish_style_pwd_dir_length`. Because v2 runs substitutions **after** layout and abbreviation:

- **Truncated or abbreviated ancestors are no longer matched by their full names:** a rule that shortened a long hidden prefix to fit within `truncation_length` (such as `'/some/long/network/path' = '/net'`) only matches if that prefix is still visible (for example, with `truncation_length = 0`).
- **Repository styling preserves region boundaries:** when `repo_root_style` or `before_repo_root_style` is set, substitutions run separately on `before_root_path`, `repo_root`, and `path`, so a rule will not match across the `repo_root` boundary.

`fish_style_pwd_dir_length` interacts with the standard truncation options in a way that can be surprising at first: if it's non-zero,
the components of the path that would normally be truncated are instead displayed with that many characters. For example, the path
`/built/this/city/on/rock/and/roll`, which would normally be displayed as `rock/and/roll`, would be displayed as
`/b/t/c/o/rock/and/roll` with `fish_style_pwd_dir_length = 1`--the path components that would normally be removed are displayed with
a single character. For `fish_style_pwd_dir_length = 2`, it would be `/bu/th/ci/on/rock/and/roll`.

</details>

### Variables

| Variable | Example               | Description                         |
| -------- | --------------------- | ----------------------------------- |
| path     | `'D:/Projects'`       | The current directory path          |
| style\*  | `'black bold dimmed'` | Mirrors the value of option `style` |

*: This variable can only be used as a part of a style string

<details>
<summary>The git repos have additional variables.</summary>

Let us consider the path `/path/to/home/git_repo/src/lib`

| Variable         | Example               | Description                             |
| ---------------- | --------------------- | --------------------------------------- |
| before_root_path | `'/path/to/home/'`    | The path before git root directory path |
| repo_root        | `'git_repo'`          | The git root directory name             |
| path             | `'/src/lib'`          | The remaining path                      |
| style            | `'black bold dimmed'` | Mirrors the value of option `style`     |
| repo_root_style  | `'underline white'`   | Style for git root directory name       |

</details>

### Example

```toml
# ~/.config/starship.toml

[directory]
truncation_length = 8
truncation_symbol = '…/'
```
