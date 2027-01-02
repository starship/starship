# R

The `rlang` module shows the currently installed version of [R](https://www.r-project.org/). The module will be shown if
any of the following conditions are met:

- The current directory contains a file with the `.R` extension.
- The current directory contains a file with the `.Rd` extension.
- The current directory contains a file with the `.Rmd` extension.
- The current directory contains a file with the `.Rproj` extension.
- The current directory contains a file with the `.Rsx` extension.
- The current directory contains a `DESCRIPTION` file
- The current directory contains a `.Rproj.user` folder

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                             | Mô tả                                                                     |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Định dạng cho module.                                                     |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'📐 '`                              | A format string representing the symbol of R.                             |
| `style`             | `'blue bold'`                        | Kiểu cho module.                                                          |
| `detect_extensions` | `['R', 'Rd', 'Rmd', 'Rproj', 'Rsx']` | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này                        |
| `detect_files`      | `['DESCRIPTION']`                    | Tên tệp nào sẽ kích hoạt mô-đun này                                       |
| `detect_folders`    | `['.Rproj.user']`                    | Thư mục nào sẽ kích hoạt mô-đun này                                       |
| `disabled`          | `false`                              | Disables the `rlang` module.                                              |

### Các biến

| Biến    | Ví dụ         | Mô tả                      |
| ------- | ------------- | -------------------------- |
| version | `v4.0.5`      | The version of `R`         |
| symbol  |               | Giá trị ghi đè của `style` |
| style   | `'blue bold'` | Giá trị ghi đè của `style` |

### Ví dụ

```toml
# ~/.config/starship.toml

[rlang]
format = 'with [📐 $version](blue bold) '
```
