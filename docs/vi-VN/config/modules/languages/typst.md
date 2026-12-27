# Typst

The `typst` module shows the current installed version of Typst used in a project.

By default, the module will be shown if any of the following conditions are met:

- Thư mục hiện tại chứa một tập tin `template.typ`
- The current directory contains any `*.typ` file

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                             | Mô tả                                                                     |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'t '`                               | A format string representing the symbol of Typst                          |
| `style`             | `'bold #0093A7'`                     | Kiểu cho module.                                                          |
| `detect_extensions` | `['typ']`                            | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `['template.typ']`                   | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `[]`                                 | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `disabled`          | `false`                              | Disables the `typst` module.                                              |

### Các biến

| Biến          | Ví dụ    | Mô tả                                           |
| ------------- | -------- | ----------------------------------------------- |
| version       | `v0.9.0` | The version of `typst`, alias for typst_version |
| typst_version | `ví dụ`  | The current Typst version                       |
| symbol        |          | Giá trị ghi đè của `style`                      |
| style\*       |          | Giá trị ghi đè của `style`                      |

\*: Biến này có thể chỉ được sử dụng như một phần của style string
