# Battery

Модуль `battery` показує наскільки заряджена батарея пристрою і стан заряджання.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### Параметри

| Параметр             | Стандартно                        | Опис                                      |
| -------------------- | --------------------------------- | ----------------------------------------- |
| `full_symbol`        | `'󰁹 '`                           | Символ, повного заряду батареї.           |
| `charging_symbol`    | `'󰂄 '`                           | Символ процесу заряджання.                |
| `discharging_symbol` | `'󰂃 '`                           | Символ, коли батарея розряджається.       |
| `unknown_symbol`     | `'󰂑 '`                           | Символ, коли стан батареї невідомий.      |
| `empty_symbol`       | `'󰂎 '`                           | Символ повністю розрядженої батареї.      |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused. |
| `format`             | `'[$symbol$percentage]($style) '` | Формат модуля.                            |
| `display`            | [link](#battery-display)          | Граничні значення і стиль модуля.         |
| `disabled`           | `false`                           | Вимикає модуль `battery`.                 |

### Приклад

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

Параметр конфігурації `display` використовується для визначення, коли має показуватись індикатор заряду батареї (threshold), який символ використовуватиметься (symbol) і як він виглядає (style).
Якщо параметр `display` не встановлено. Стандартне значення є таким, як зазначено нижче:

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

Типові значення для опції `charging_symbol` і `discharging_symbol` є відповідно типовими значеннями параметрів `charging_symbol` та `discharging_symbol` `батареї`.

#### Параметри

Параметр `display` є масивом з наступної таблиці.

| Параметр             | Стандартно   | Опис                                                                                                                                     |
| -------------------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | Верхня межа для параметра.                                                                                                               |
| `style`              | `'red bold'` | Стиль, який використовується, якщо параметр використовується.                                                                            |
| `charging_symbol`    |              | Необов'язковий символ, що показується якщо параметр display використовується, стандартно використовується параметр `charging_symbol`.    |
| `discharging_symbol` |              | Необов'язковий символ, що показується якщо параметр display використовується, стандартно використовується параметр `discharging_symbol`. |

#### Приклад

```toml
[[battery.display]] # стиль 'bold red' та discharging_symbol, якщо заряд між 0% та 10%
threshold = 10
style = 'bold red'

[[battery.display]] # стиль 'bold yellow' та символ 💦, якщо заряд між 10% та 30%
threshold = 30
style = 'bold yellow'
discharging_symbol = '💦'

# якщо рівень заряду понад 30%, індикатор заряду не показується
```
