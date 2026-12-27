# Fortran

The `fortran` module shows the current compiler version of Fortran.

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                                                                                                    | Mô tả                                                                     |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `symbol`            | `'🅵  '`                                                                                                                    | The symbol used before displaying the version of Fortran.                 |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                                                                | Định dạng cho module.                                                     |
| `version_format`    | `'${raw}'`                                                                                                                  | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold purple'`                                                                                                             | Kiểu cho module.                                                          |
| `detect_extensions` | `['f', 'F', 'for', 'FOR', 'ftn', 'FTN', 'f77', 'F77', 'f90', 'F90', 'f95', 'F95','f03', 'F03', 'f08', 'F08', 'f18', 'F18']` | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `['fpm.toml']`                                                                                                              | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `[]`                                                                                                                        | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `commands`          | `[ [ 'gfortran', '--version' ], [ 'flang', '--version' ], [ 'flang-new', '--version' ] ]`                                   | How to detect what the compiler is                                        |
| `disabled`          | `false`                                                                                                                     | Disables the `fortran` module.                                            |

### Các biến

| Biến    | Ví dụ    | Mô tả                               |
| ------- | -------- | ----------------------------------- |
| name    | gfortran | The name of the compiler            |
| version | `14.2.0` | The version of the Fortran compiler |
| symbol  |          | Giá trị ghi đè của `style`          |
| style\* |          | Giá trị ghi đè của `style`          |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['myfortran', '--version']`. Starship will try executing each command until it gets a result on STDOUT.

If a Fortran compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/).
