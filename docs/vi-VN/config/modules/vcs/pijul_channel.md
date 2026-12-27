# Pijul Channel

The `pijul_channel` module shows the active channel of the repo in your current directory.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                          | Mô tả                                                                                |
| ------------------- | --------------------------------- | ------------------------------------------------------------------------------------ |
| `symbol`            | `' '`                            | The symbol used before the pijul channel name of the repo in your current directory. |
| `style`             | `'bold purple'`                   | Kiểu cho module.                                                                     |
| `format`            | `'on [$symbol$channel]($style) '` | Định dạng cho module.                                                                |
| `truncation_length` | `2^63 - 1`                        | Truncates the pijul channel name to `N` graphemes                                    |
| `truncation_symbol` | `'…'`                             | Biểu tượng sử dụng để nhận biết một tên nhánh được rút gọn.                          |
| `disabled`          | `true`                            | Disables the `pijul` module.                                                         |
