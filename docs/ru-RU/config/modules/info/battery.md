# Батарея

Модуль `battery` показывает насколько заряжена батарея девайса и статус зарядки на данный момент.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### Опции

| Параметр             | По умолчанию                      | Описание                                                |
| -------------------- | --------------------------------- | ------------------------------------------------------- |
| `full_symbol`        | `'󰁹 '`                           | Символ, отображаемый при полной батарее.                |
| `charging_symbol`    | `'󰂄 '`                           | Символ, показываемый при зарядке аккумулятора.          |
| `discharging_symbol` | `'󰂃 '`                           | Символ, показываемый при разрядке аккумулятора.         |
| `unknown_symbol`     | `'󰂑 '`                           | Символ, отображаемый при неизвестном состоянии батареи. |
| `empty_symbol`       | `'󰂎 '`                           | Символ, отображаемый при пустом состоянии батареи.      |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused.               |
| `format`             | `'[$symbol$percentage]($style) '` | Формат модуля.                                          |
| `display`            | [ссылка](#battery-display)        | Порог отображения и стиль для модуля.                   |
| `disabled`           | `false`                           | Отключает модуль `battery`.                             |

### Пример

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

The `display` configuration option is used to define when the battery indicator should be shown (threshold), which symbol would be used (symbol), and what it would like (style).
Если `display` не предоставлено. Значение по умолчанию:

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

The default value for the `charging_symbol` and `discharging_symbol` option is respectively the value of `battery`'s `charging_symbol` and `discharging_symbol` option.

#### Опции

Опция `display` представляет собой массив следующей таблицы.

| Параметр             | По умолчанию | Описание                                                                                                  |
| -------------------- | ------------ | --------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | Верхняя граница опции отображения.                                                                        |
| `style`              | `'red bold'` | Используемый стиль, если используется опция отображения.                                                  |
| `charging_symbol`    |              | Optional symbol displayed if display option is in use, defaults to battery's `charging_symbol` option.    |
| `discharging_symbol` |              | Optional symbol displayed if display option is in use, defaults to battery's `discharging_symbol` option. |

#### Пример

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
