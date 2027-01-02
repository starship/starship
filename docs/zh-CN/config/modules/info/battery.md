# 电池

The `battery` module shows how charged the device's battery is and its current charging status.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### 配置项

| 选项                   | 默认值                               | 描述                                        |
| -------------------- | --------------------------------- | ----------------------------------------- |
| `full_symbol`        | `'󰁹 '`                           | 显示于电池充满时。                                 |
| `charging_symbol`    | `'󰂄 '`                           | 显示于正在充电时。                                 |
| `discharging_symbol` | `'󰂃 '`                           | 显示于电池放电时。                                 |
| `unknown_symbol`     | `'󰂑 '`                           | 显示于电池状态未知时                                |
| `empty_symbol`       | `'󰂎 '`                           | 显示于电池状态为空时                                |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused. |
| `format`             | `'[$symbol$percentage]($style) '` | 组件格式化模板。                                  |
| `dispaly`            | [见下文](#battery-display)           | 电量显示阈值和样式。                                |
| `disabled`           | `false`                           | 禁用 `battery` 组件。                          |

### 示例

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

`display` 配置选项用于定义电量指示器的显示规则，包括显示阈值（threshold）、使用的符号（symbol）以及样式（style）。如果没有`display`配置。默认配置如下：

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

`charging_symbol` 和 `discharging_symbol` 选项的默认值，分别继承自 `battery` 配置中的 `charging_symbol` 和 `discharging_symbol` 设置。

#### 配置项

`display`选项为一个数组，其元素结构如下表所示。

| 选项                   | 默认值          | 描述                                                                                                        |
| -------------------- | ------------ | --------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | 当前显示设置的电量上限（见示例）                                                                                          |
| `style`              | `'red bold'` | 若组件被显示，则使用此样式                                                                                             |
| `charging_symbol`    |              | Optional symbol displayed if display option is in use, defaults to battery's `charging_symbol` option.    |
| `discharging_symbol` |              | Optional symbol displayed if display option is in use, defaults to battery's `discharging_symbol` option. |

#### 示例

```toml
[[battery.display]]  # 当电量处于 0% 至 10% 区间时，应用 ‘bold red’ 样式，并使用 discharging_symbol
threshold = 10
style = 'bold red'

[[battery.display]]  # 当电量在 10% 到 30% 时以 "bold yellow" 样式，并使用 discharging_symbol'💦'
threshold = 30
style = 'bold yellow'
discharging_symbol = '💦 '
# 当电量在 30% 时以上时，电池指示器组件将不会显示出来
```
