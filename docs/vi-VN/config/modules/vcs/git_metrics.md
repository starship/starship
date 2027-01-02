# Git Metrics

The `git_metrics` module will show the number of added and deleted lines in the current git repository.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Các tuỳ chọn

| Tuỳ chọn             | Mặc định                                                     | Mô tả                                                                                                                         |
| -------------------- | ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `added_style`        | `'bold green'`                                               | The style for the added count.                                                                                                |
| `deleted_style`      | `'bold red'`                                                 | The style for the deleted count.                                                                                              |
| `only_nonzero_diffs` | `true`                                                       | Render status only for changed items.                                                                                         |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | Định dạng cho module.                                                                                                         |
| `disabled`           | `true`                                                       | Disables the `git_metrics` module.                                                                                            |
| `ignore_submodules`  | `false`                                                      | Ignore changes to submodules (only applies when the Git executable is used)                                                   |
| `mode`               | `"all"`                                                      | Controls how changes are counted: `"unstaged"` counts only unstaged changes; `"all"` counts both staged and unstaged changes. |

### Các biến

| Biến            | Ví dụ | Mô tả                                       |
| --------------- | ----- | ------------------------------------------- |
| added           | `1`   | The current number of added lines           |
| deleted         | `2`   | The current number of deleted lines         |
| added_style\*   |       | Mirrors the value of option `added_style`   |
| deleted_style\* |       | Mirrors the value of option `deleted_style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[git_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
mode = "all"
```
