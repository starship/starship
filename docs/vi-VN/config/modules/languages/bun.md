# Bun

The `bun` module shows the currently installed version of the [bun](https://bun.sh) JavaScript runtime.
Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- Thư mục hiện tại chứa một tập tin `bun.lock`
- Thư mục hiện tại chứa một tập tin `bun.lockb`
- Thư mục hiện tại chứa một tập tin `bunfig.toml`

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                   | Mô tả                                                                     |
| ------------------- | ------------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`       | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                                | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🥟 '`                                    | A format string representing the symbol of Bun.                           |
| `detect_extensions` | `[]`                                       | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `[]`                                       | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `style`             | `'bold red'`                               | Kiểu cho module.                                                          |
| `disabled`          | `false`                                    | Disables the `bun` module.                                                |

### Các biến

| Biến    | Ví dụ    | Mô tả                      |
| ------- | -------- | -------------------------- |
| version | `v0.1.4` | The version of `bun`       |
| symbol  |          | Giá trị ghi đè của `style` |
| style\* |          | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

#### Customize the format

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```
