# Mojo

The `mojo` module shows the current version of [Mojo programming language](https://www.modular.com/mojo) installed

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                              | Mô tả                                                  |
| ------------------- | ------------------------------------- | ------------------------------------------------------ |
| `format`            | `'with [$symbol($version )]($style)'` | Định dạng cho module.                                  |
| `symbol`            | `'🔥 '`                               | The symbol used before displaying the version of Mojo. |
| `style`             | `'bold 208'`                          | Kiểu cho module.                                       |
| `disabled`          | `false`                               | Disables the `mojo` module.                            |
| `detect_extensions` | `['mojo', '🔥']`                      | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.    |
| `detect_files`      | `[]`                                  | Những tên tệp nào sẽ kích hoạt mô-đun này.             |
| `detect_folders`    | `[]`                                  | Những thư mục nào sẽ kích hoạt mô-đun này.             |

### Các biến

| Biến    | Ví dụ    | Mô tả                      |
| ------- | -------- | -------------------------- |
| version | `24.4.0` | The version of `mojo`      |
| symbol  |          | Giá trị ghi đè của `style` |
| style\* |          | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[mojo]
format = 'via [mojo ($version )($hash )]($style)'
```
