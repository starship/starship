# Buf

The `buf` module shows the currently installed version of [Buf](https://buf.build). By default, the module is shown if the current directory contains a [`buf.yaml`](https://docs.buf.build/configuration/v1/buf-yaml), [`buf.gen.yaml`](https://docs.buf.build/configuration/v1/buf-gen-yaml), or [`buf.work.yaml`](https://docs.buf.build/configuration/v1/buf-work-yaml) configuration file.

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                        | Mô tả                                                 |
| ------------------- | ----------------------------------------------- | ----------------------------------------------------- |
| `format`            | `'with [$symbol($version )]($style)'`           | The format for the `buf` module.                      |
| `version_format`    | `'v${raw}'`                                     | The version format.                                   |
| `symbol`            | `'🐃 '`                                         | The symbol used before displaying the version of Buf. |
| `detect_extensions` | `[]`                                            | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.   |
| `detect_files`      | `['buf.yaml', 'buf.gen.yaml', 'buf.work.yaml']` | Những tên tệp nào sẽ kích hoạt mô-đun này.            |
| `detect_folders`    | `[]`                                            | Những thư mục nào sẽ kích hoạt mô-đun này.            |
| `style`             | `'bold blue'`                                   | Kiểu cho module.                                      |
| `disabled`          | `false`                                         | Vô hiệu mô đun `elixir`.                              |

### Các biến

| Biến      | Ví dụ    | Mô tả                      |
| --------- | -------- | -------------------------- |
| `version` | `v1.0.0` | The version of `buf`       |
| `symbol`  |          | Giá trị ghi đè của `style` |
| `style`\* |          | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[buf]
symbol = '🦬 '
```
