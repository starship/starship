# Lua

The `lua` module shows the currently installed version of [Lua](http://www.lua.org/).
Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- The current directory contains a `.lua-version` file
- The current directory contains a `lua` directory
- The current directory contains a file with the `.lua` extension

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                             | Mô tả                                                                      |
| ------------------- | ------------------------------------ | -------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Định dạng cho module.                                                      |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch`  |
| `symbol`            | `'🌙 '`                              | A format string representing the symbol of Lua.                            |
| `detect_extensions` | `['lua']`                            | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                        |
| `detect_files`      | `['.lua-version']`                   | Những tên tệp nào sẽ kích hoạt mô-đun này.                                 |
| `detect_folders`    | `['lua']`                            | Những thư mục nào sẽ kích hoạt mô-đun này.                                 |
| `style`             | `'bold blue'`                        | Kiểu cho module.                                                           |
| `lua_binary`        | `'lua'`                              | Configures the lua binary that Starship executes when getting the version. |
| `disabled`          | `false`                              | Disables the `lua` module.                                                 |

### Các biến

| Biến    | Ví dụ    | Mô tả                      |
| ------- | -------- | -------------------------- |
| version | `v5.4.0` | The version of `lua`       |
| symbol  |          | Giá trị ghi đè của `style` |
| style\* |          | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[lua]
format = 'via [🌕 $version](bold blue) '
```
