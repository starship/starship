# Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- Thư mục hiện tại chứa một tập tin `stack.yaml`
- Đường dẫn hiện tại chứa một tập tin `cabal.project`
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                             | Mô tả                                               |
| ------------------- | ------------------------------------ | --------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Định dạng cho module.                               |
| `symbol`            | `'λ '`                               | A format string representing the symbol of Haskell  |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này. |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | Những tên tệp nào sẽ kích hoạt mô-đun này.          |
| `detect_folders`    | `[]`                                 | Những thư mục nào sẽ kích hoạt mô-đun này.          |
| `style`             | `'bold purple'`                      | Kiểu cho module.                                    |
| `disabled`          | `false`                              | Disables the `haskell` module.                      |

### Các biến

| Biến         | Ví dụ       | Mô tả                                                                                   |
| ------------ | ----------- | --------------------------------------------------------------------------------------- |
| version      |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot     | `lts-18.12` | Currently selected Stack snapshot                                                       |
| ghc\_version | `9.2.1`     | Currently installed GHC version                                                         |
| symbol       |             | Giá trị ghi đè của `style`                                                              |
| style\*      |             | Giá trị ghi đè của `style`                                                              |

\*: Biến này có thể chỉ được sử dụng như một phần của style string
