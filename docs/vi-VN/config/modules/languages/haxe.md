# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                       | Mô tả                                                                     |
| ------------------- | ---------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`           | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                                    | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `symbol`            | `'⌘ '`                                         | A format string representing the symbol of Haxe.                          |
| `style`             | `'bold fg:202'`                                | Kiểu cho module.                                                          |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                               |

### Các biến

| Biến    | Ví dụ    | Mô tả                      |
| ------- | -------- | -------------------------- |
| version | `v4.2.5` | The version of `haxe`      |
| symbol  |          | Giá trị ghi đè của `style` |
| style\* |          | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
