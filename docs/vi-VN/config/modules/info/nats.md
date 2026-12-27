# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### Các tuỳ chọn

| Tuỳ chọn   | Mặc định                      | Mô tả                                                        |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `symbol`   | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | Kiểu cho module.                                             |
| `format`   | `'[$symbol($name )]($style)'` | Định dạng cho module.                                        |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### Các biến

| Biến    | Ví dụ       | Mô tả                        |
| ------- | ----------- | ---------------------------- |
| name    | `localhost` | The name of the NATS context |
| symbol  |             | Giá trị ghi đè của `style`   |
| style\* |             | Giá trị ghi đè của `style`   |

### Ví dụ

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
