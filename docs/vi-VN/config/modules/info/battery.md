# Battery

The `battery` module shows how charged the device's battery is and its current charging status.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### Các tuỳ chọn

| Tuỳ chọn             | Mặc định                          | Mô tả                                                    |
| -------------------- | --------------------------------- | -------------------------------------------------------- |
| `full_symbol`        | `'󰁹 '`                           | Kí hiệu cho biết khi pin đầy.                            |
| `charging_symbol`    | `'󰂄 '`                           | Kí hiệu cho biết khi ping đang sạc.                      |
| `discharging_symbol` | `'󰂃 '`                           | Kí hiệu cho biết khi pin đang không sạc.                 |
| `unknown_symbol`     | `'󰂑 '`                           | Kí hiệu cho biết khi trạng thái pin không được xác định. |
| `empty_symbol`       | `'󰂎 '`                           | Kí hiệu cho biết khi hết pin.                            |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused.                |
| `format`             | `'[$symbol$percentage]($style) '` | Định dạng cho module.                                    |
| `hiển thị`           | [link](#battery-display)          | Ngưỡng hiển thị và kiểu cho module.                      |
| `disabled`           | `false`                           | Vô hiệu `battery` module.                                |

### Ví dụ

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

The `display` configuration option is used to define when the battery indicator should be shown (threshold), which symbol would be used (symbol), and what it would like (style).
If no `display` is provided. Mặc định như sau:

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

The default value for the `charging_symbol` and `discharging_symbol` option is respectively the value of `battery`'s `charging_symbol` and `discharging_symbol` option.

#### Các tuỳ chọn

Tuỳ chọn `display` là một mảng của của bảng sau.

| Tuỳ chọn             | Mặc định     | Mô tả                                                                                                     |
| -------------------- | ------------ | --------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | Cận trên cho tuỳ chọn hiển thị.                                                                           |
| `style`              | `'red bold'` | Kiểu sử dụng nếu tuỳ chọn hiển thị được sử dụng bên trong.                                                |
| `charging_symbol`    |              | Optional symbol displayed if display option is in use, defaults to battery's `charging_symbol` option.    |
| `discharging_symbol` |              | Optional symbol displayed if display option is in use, defaults to battery's `discharging_symbol` option. |

#### Ví dụ

```toml
[[battery.display]] # 'bold red' style and discharging_symbol when capacity is between 0% and 10%
threshold = 10
style = 'bold red'

[[battery.display]] # 'bold yellow' style and 💦 symbol when capacity is between 10% and 30%
threshold = 30
style = 'bold yellow'
discharging_symbol = '💦 '

# when capacity is over 30%, the battery indicator will not be displayed
```
