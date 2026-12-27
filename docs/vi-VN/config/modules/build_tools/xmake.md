# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). Mặc định
module sẽ được kích hoạt nếu thoả mãn bất kì điều kiện nào dưới đây:

- Thư mục hiện tại chứa một tập tin `xmake.lua`

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                             | Mô tả                                                                     |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'△ '`                               | The symbol used before the version of xmake.                              |
| `detect_extensions` | `[]`                                 | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này                        |
| `detect_files`      | `['xmake.lua']`                      | Tên tệp nào sẽ kích hoạt mô-đun này                                       |
| `detect_folders`    | `[]`                                 | Thư mục nào sẽ kích hoạt mô-đun này                                       |
| `style`             | `'bold green'`                       | Kiểu cho module.                                                          |
| `disabled`          | `false`                              | Disables the `xmake` module.                                              |

### Các biến

| Biến    | Ví dụ    | Mô tả                      |
| ------- | -------- | -------------------------- |
| version | `v2.9.5` | The version of xmake       |
| symbol  |          | Giá trị ghi đè của `style` |
| style\* |          | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string
