# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                 | Mô tả                                                                     |
| ------------------- | ---------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'` | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                              | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `['.metals']`                            | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `symbol`            | `'🆂 '`                                  | A format string representing the symbol of Scala.                         |
| `style`             | `'red bold'`                             | Kiểu cho module.                                                          |
| `disabled`          | `false`                                  | Disables the `scala` module.                                              |

### Các biến

| Biến    | Ví dụ    | Mô tả                      |
| ------- | -------- | -------------------------- |
| version | `2.13.5` | The version of `scala`     |
| symbol  |          | Giá trị ghi đè của `style` |
| style\* |          | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
