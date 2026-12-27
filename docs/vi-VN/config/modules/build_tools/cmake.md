# CMake

The `cmake` module shows the currently installed version of [CMake](https://cmake.org/). Mặc định
module sẽ được kích hoạt nếu thoả mãn bất kì điều kiện nào dưới đây:

- Đường dẫn hiện tại chứa một tập tin `CmakeLists.txt`
- Đường dẫn hiện tại chứa một tập tin `CMakeCache.txt`

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                               | Mô tả                                                                     |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`   | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                            | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'△ '`                                 | Kí hiệu sử dụng trước phiên bản của cmake.                                |
| `detect_extensions` | `[]`                                   | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này                        |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | Tên tệp nào sẽ kích hoạt mô-đun này                                       |
| `detect_folders`    | `[]`                                   | Thư mục nào sẽ kích hoạt mô-đun này                                       |
| `style`             | `'bold blue'`                          | Kiểu cho module.                                                          |
| `disabled`          | `false`                                | Vô hiệu hoá `cmake` module.                                               |

### Các biến

| Biến    | Ví dụ     | Mô tả                      |
| ------- | --------- | -------------------------- |
| version | `v3.17.3` | Phiên bản của cmake        |
| symbol  |           | Giá trị ghi đè của `style` |
| style\* |           | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string
