# 電池

The `battery` module shows how charged the device's battery is and its current charging status.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### 選項

| 選項                   | 預設                                | 說明                                        |
| -------------------- | --------------------------------- | ----------------------------------------- |
| `full_symbol`        | `'󰁹 '`                           | 當電池充飽時顯示的符號。                              |
| `charging_symbol`    | `'󰂄 '`                           | 當電池正在充電時顯示的符號。                            |
| `discharging_symbol` | `'󰂃 '`                           | 當電池正在放電時顯示的符號。                            |
| `unknown_symbol`     | `'󰂑 '`                           | 當電池狀態不明時顯示的符號。                            |
| `empty_symbol`       | `'󰂎 '`                           | 當電池沒電時顯示的符號。                              |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused. |
| `format`             | `'[$symbol$percentage]($style) '` | 此模組的格式。                                   |
| `display`            | [link](#battery-display)          | 顯示的門檻與模組的風格。                              |
| `disabled`           | `false`                           | Disables the `battery` module.            |

### 範例

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

The `display` configuration option is used to define when the battery indicator should be shown (threshold), which symbol would be used (symbol), and what it would like (style).
If no `display` is provided. 預設如下：

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

The default value for the `charging_symbol` and `discharging_symbol` option is respectively the value of `battery`'s `charging_symbol` and `discharging_symbol` option.

#### 選項

The `display` option is an array of the following table.

| 選項                   | 預設           | 說明                                                                                                        |
| -------------------- | ------------ | --------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | 顯示選項的上界。                                                                                                  |
| `style`              | `'red bold'` | 顯示選項使用時的風格。                                                                                               |
| `charging_symbol`    |              | Optional symbol displayed if display option is in use, defaults to battery's `charging_symbol` option.    |
| `discharging_symbol` |              | Optional symbol displayed if display option is in use, defaults to battery's `discharging_symbol` option. |

#### 範例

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
