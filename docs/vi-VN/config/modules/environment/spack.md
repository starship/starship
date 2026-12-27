# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                               | Mô tả                                                                                                                                                 |
| ------------------- | -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `symbol`            | `'🅢 '`                                | Kí hiệu sử dụng trước tên biến môi trường.                                                                                                            |
| `style`             | `'bold blue'`                          | Kiểu cho module.                                                                                                                                      |
| `format`            | `'via [$symbol$environment]($style) '` | Định dạng cho module.                                                                                                                                 |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                                                          |

### Các biến

| Biến        | Ví dụ        | Mô tả                         |
| ----------- | ------------ | ----------------------------- |
| environment | `astronauts` | The current spack environment |
| symbol      |              | Giá trị ghi đè của `style`    |
| style\*     |              | Giá trị ghi đè của `style`    |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
