# Singularity

The `singularity` module shows the current [Singularity](https://sylabs.io/singularity/) image, if inside a container
and `$SINGULARITY_NAME` is set.

### Các tuỳ chọn

| Tuỳ chọn   | Mặc định                       | Mô tả                                            |
| ---------- | ------------------------------ | ------------------------------------------------ |
| `format`   | `'[$symbol\[$env\]]($style) '` | Định dạng cho module.                            |
| `symbol`   | `''`                           | A format string displayed before the image name. |
| `style`    | `'bold dimmed blue'`           | Kiểu cho module.                                 |
| `disabled` | `false`                        | Disables the `singularity` module.               |

### Các biến

| Biến    | Ví dụ        | Mô tả                         |
| ------- | ------------ | ----------------------------- |
| env     | `centos.img` | The current Singularity image |
| symbol  |              | Giá trị ghi đè của `style`    |
| style\* |              | Giá trị ghi đè của `style`    |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```
