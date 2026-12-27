# C

The `c` module shows some information about your C compiler. By default
the module will be shown if the current directory contains a `.c` or `.h`
file.

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                                                      | Mô tả                                                                     |
| ------------------- | ----------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                  | The format string for the module.                                         |
| `version_format`    | `'v${raw}'`                                                                   | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'C '`                                                                        | The symbol used before displaying the compiler details                    |
| `detect_extensions` | `['c', 'h']`                                                                  | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `[]`                                                                          | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `[]`                                                                          | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `commands`          | `[ [ 'cc', '--version' ], [ 'gcc', '--version' ], [ 'clang', '--version' ] ]` | How to detect what the compiler is                                        |
| `style`             | `'bold 149'`                                                                  | Kiểu cho module.                                                          |
| `disabled`          | `false`                                                                       | Disables the `c` module.                                                  |

### Các biến

| Biến    | Ví dụ  | Mô tả                       |
| ------- | ------ | --------------------------- |
| name    | clang  | The name of the compiler    |
| version | 13.0.0 | The version of the compiler |
| symbol  |        | Giá trị ghi đè của `style`  |
| style   |        | Giá trị ghi đè của `style`  |

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycc', '--version']`. Starship will try executing each command until it gets a result on STDOUT.

If a C compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### Ví dụ

```toml
# ~/.config/starship.toml

[c]
format = 'via [$name $version]($style)'
```
