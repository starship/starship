# Akkustand

Das `battery` Modul zeigt, wie hoch der Akku des Geräts geladen ist und den aktuellen Ladestatus.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### Optionen

| Option               | Standartwert                      | Beschreibung                                                                        |
| -------------------- | --------------------------------- | ----------------------------------------------------------------------------------- |
| `full_symbol`        | `'󰁹 '`                           | Das Symbol das angezeigt wird wenn der Akku voll geladen ist.                       |
| `charging_symbol`    | `'󰂄 '`                           | Das Symbol das angezeigt wird wenn der Akku aufgeladen wird.                        |
| `discharging_symbol` | `'󰂃 '`                           | Das Symbol, das angezeigt wird, wenn die Batterie entladen wird.                    |
| `unknown_symbol`     | `'󰂑 '`                           | Das Symbol, das angezeigt wird, wenn der Batteriezustand unbekannt ist.             |
| `empty_symbol`       | `'󰂎 '`                           | Das Symbol, das angezeigt wird, wenn die Batterie leer ist.                         |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused.                                           |
| `format`             | `'[$symbol$percentage]($style) '` | Das Format für das Modul.                                                           |
| `display`            | [link](#battery-display)          | Stellt den Grenzwert ein ab dem der Ladezustand (das battery-Modul) angezeigt wird. |
| `disabled`           | `false`                           | Disables the `battery` module.                                                      |

### Beispiel

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

The `display` configuration option is used to define when the battery indicator should be shown (threshold), which symbol would be used (symbol), and what it would like (style).
Wenn `display` nicht angegeben ist. Die Standardwerte sind folgende:

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

The default value for the `charging_symbol` and `discharging_symbol` option is respectively the value of `battery`'s `charging_symbol` and `discharging_symbol` option.

#### Optionen

Die `display`-Option beinhaltet ein Array mit den folgenden Werten.

| Option               | Standartwert | Beschreibung                                                                                              |
| -------------------- | ------------ | --------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | Der Schwellenwert zur Anzeige dieser Option.                                                              |
| `style`              | `'red bold'` | Der Stil, der zur Anzeige dieser Option verwendet wird.                                                   |
| `charging_symbol`    |              | Optional symbol displayed if display option is in use, defaults to battery's `charging_symbol` option.    |
| `discharging_symbol` |              | Optional symbol displayed if display option is in use, defaults to battery's `discharging_symbol` option. |

#### Beispiel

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
