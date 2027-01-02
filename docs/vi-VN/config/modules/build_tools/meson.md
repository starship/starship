# Meson

The `meson` module shows the current Meson developer environment status.

The Meson project name is displayed when `$MESON_DEVENV` is set to `1` and `$MESON_PROJECT_NAME` is non-empty.

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                           | Mô tả                                                                                     |
| ------------------- | ---------------------------------- | ----------------------------------------------------------------------------------------- |
| `truncation_length` | `2^32 - 1`                         | Truncates a project name to `N` graphemes.                                                |
| `truncation_symbol` | `'…'`                              | The symbol used to indicate a project name was truncated. You can use `''` for no symbol. |
| `format`            | `'via [$symbol$project]($style) '` | Định dạng cho module.                                                                     |
| `symbol`            | `'⬢ '`                             | The symbol used before displaying the project name.                                       |
| `style`             | `'blue bold'`                      | Kiểu cho module.                                                                          |
| `disabled`          | `false`                            | Disables the `meson` module.                                                              |

### Các biến

| Biến    | Ví dụ      | Mô tả                          |
| ------- | ---------- | ------------------------------ |
| project | `starship` | The current Meson project name |
| symbol  | `🐏`       | Giá trị ghi đè của `style`     |
| style\* |            | Giá trị ghi đè của `style`     |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[meson]
disabled = false
truncation_symbol = '--'
symbol = ' '
style = 'bold dimmed green'
```
