# バッテリー

The `battery` module shows how charged the device's battery is and its current charging status.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### オプション

| オプション                | デフォルト                             | 説明                                        |
| -------------------- | --------------------------------- | ----------------------------------------- |
| `full_symbol`        | `'󰁹 '`                           | バッテリーが満タンのときに表示される記号です。                   |
| `charging_symbol`    | `'󰂄 '`                           | バッテリーの充電中に表示される記号です。                      |
| `discharging_symbol` | `'󰂃 '`                           | バッテリーが放電しているときに表示される記号です。                 |
| `unknown_symbol`     | `'󰂑 '`                           | バッテリー状態が不明なときに表示される記号です。                  |
| `empty_symbol`       | `'󰂎 '`                           | バッテリーが空のときに表示される記号です。                     |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused. |
| `format`             | `'[$symbol$percentage]($style) '` | module のフォーマットです。                         |
| `display`            | [link](#battery-display)          | モジュールの閾値とスタイルを表示します。                      |
| `disabled`           | `false`                           | Disables the `battery` module.            |

### 設定例

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

The `display` configuration option is used to define when the battery indicator should be shown (threshold), which symbol would be used (symbol), and what it would like (style).
If no `display` is provided. デフォルトは次のとおりです。

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

The default value for the `charging_symbol` and `discharging_symbol` option is respectively the value of `battery`'s `charging_symbol` and `discharging_symbol` option.

#### オプション

The `display` option is an array of the following table.

| オプション                | デフォルト        | 説明                                                                                                        |
| -------------------- | ------------ | --------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | バッテリーが表示される上限です。                                                                                          |
| `style`              | `'red bold'` | displayオプションが使用されている場合のスタイルです。                                                                            |
| `charging_symbol`    |              | Optional symbol displayed if display option is in use, defaults to battery's `charging_symbol` option.    |
| `discharging_symbol` |              | Optional symbol displayed if display option is in use, defaults to battery's `discharging_symbol` option. |

#### 設定例

```toml
[[battery.display]] # バッテリー容量が0～10%の時'bold red'(太字の赤)でdischarging_symbolを表示
threshold = 10
style = 'bold red'

[[battery.display]] # バッテリー容量が10～30%の時'bold yellow'(太字の黄)で記号💦を表示
threshold = 30
style = 'bold yellow'
discharging_symbol = '💦 '

# バッテリー容量が30%より大きい時、バッテリーインジケータは非表示
```
