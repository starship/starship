# Container

The `container` module displays a symbol and container name, if inside a container.

### Các tuỳ chọn

| Tuỳ chọn   | Mặc định                         | Mô tả                                     |
| ---------- | -------------------------------- | ----------------------------------------- |
| `symbol`   | `'⬢'`                            | The symbol shown, when inside a container |
| `style`    | `'bold red dimmed'`              | Kiểu cho module.                          |
| `format`   | `'[$symbol \[$name\]]($style) '` | Định dạng cho module.                     |
| `disabled` | `false`                          | Disables the `container` module.          |

### Các biến

| Biến    | Ví dụ               | Mô tả                      |
| ------- | ------------------- | -------------------------- |
| name    | `fedora-toolbox:35` | The name of the container  |
| symbol  |                     | Giá trị ghi đè của `style` |
| style\* |                     | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
