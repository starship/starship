# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/)
The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                            | Mô tả                                                                     |
| ------------------- | ----------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | Định dạng cho module.                                                     |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'S '`                              | A format string representing the symbol of Solidity                       |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                        |
| `detect_extensions` | `['sol']`                           | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `[]`                                | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `[]`                                | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `style`             | `'bold blue'`                       | Kiểu cho module.                                                          |
| `disabled`          | `false`                             | Disables this module.                                                     |

### Các biến

| Biến    | Ví dụ    | Mô tả                      |
| ------- | -------- | -------------------------- |
| version | `v0.8.1` | The version of `solidity`  |
| symbol  |          | Giá trị ghi đè của `style` |
| style\* |          | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
