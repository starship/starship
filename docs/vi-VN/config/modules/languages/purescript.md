# PureScript

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- Thư mục hiện tại chứa một tập tin `spago.dhall`
- Thư mục hiện tại chứa một tập tin `spago.yaml`
- Thư mục hiện tại chứa một tập tin `spago.lock`
- The current directory contains a file with the `.purs` extension

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                      | Mô tả                                                                     |
| ------------------- | --------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`          | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                                   | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'<=> '`                                      | The symbol used before displaying the version of PureScript.              |
| `detect_extensions` | `['purs']`                                    | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `[]`                                          | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `style`             | `'bold white'`                                | Kiểu cho module.                                                          |
| `disabled`          | `false`                                       | Disables the `purescript` module.                                         |

### Các biến

| Biến    | Ví dụ    | Mô tả                       |
| ------- | -------- | --------------------------- |
| version | `0.13.5` | The version of `purescript` |
| symbol  |          | Giá trị ghi đè của `style`  |
| style\* |          | Giá trị ghi đè của `style`  |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```
