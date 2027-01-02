# Memory Usage

The `memory_usage` module shows current system memory and swap usage.

By default the swap usage is displayed if the total system swap is non-zero.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Các tuỳ chọn

| Tuỳ chọn    | Mặc định                                  | Mô tả                                                    |
| ----------- | ----------------------------------------- | -------------------------------------------------------- |
| `threshold` | `75`                                      | Hide the memory usage unless it exceeds this percentage. |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | Định dạng cho module.                                    |
| `symbol`    | `'🐏 '`                                   | The symbol used before displaying the memory usage.      |
| `style`     | `'white bold dimmed'`                     | Kiểu cho module.                                         |
| `disabled`  | `true`                                    | Disables the `memory_usage` module.                      |

### Các biến

| Biến         | Ví dụ         | Mô tả                                                              |
| ------------ | ------------- | ------------------------------------------------------------------ |
| ram          | `31GiB/65GiB` | The usage/total RAM of the current system memory.                  |
| ram_pct      | `48%`         | The percentage of the current system memory.                       |
| swap\*\*     | `1GiB/4GiB`   | The swap memory size of the current system swap memory file.       |
| swap_pct\*\* | `77%`         | The swap memory percentage of the current system swap memory file. |
| symbol       | `🐏`          | Giá trị ghi đè của `style`                                         |
| style\*      |               | Giá trị ghi đè của `style`                                         |

\*: This variable can only be used as a part of a style string \*\*: The SWAP file information is only displayed if detected on the current system

### Ví dụ

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```
