# Guix-shell

The `guix_shell` module shows the [guix-shell](https://guix.gnu.org/manual/devel/en/html_node/Invoking-guix-shell.html) environment.
The module will be shown when inside a guix-shell environment.

### Các tuỳ chọn

| Tuỳ chọn   | Mặc định                   | Mô tả                                                  |
| ---------- | -------------------------- | ------------------------------------------------------ |
| `format`   | `'via [$symbol]($style) '` | Định dạng cho module.                                  |
| `symbol`   | `'🐃 '`                    | A format string representing the symbol of guix-shell. |
| `style`    | `'yellow bold'`            | Kiểu cho module.                                       |
| `disabled` | `false`                    | Disables the `guix_shell` module.                      |

### Các biến

| Biến    | Ví dụ | Mô tả                      |
| ------- | ----- | -------------------------- |
| symbol  |       | Giá trị ghi đè của `style` |
| style\* |       | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[guix_shell]
disabled = true
format = 'via [🐂](yellow bold) '
```
