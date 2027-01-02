# Bateria

The `battery` module shows how charged the device's battery is and its current charging status.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### Opções

| Opções               | Padrão                            | Descrição                                                    |
| -------------------- | --------------------------------- | ------------------------------------------------------------ |
| `full_symbol`        | `'󰁹 '`                           | O simbolo exibido quando a bateria estiver cheia.            |
| `charging_symbol`    | `'󰂄 '`                           | O simbolo exibido quando a bateria está carregando.          |
| `discharging_symbol` | `'󰂃 '`                           | O simbolo exibido quando a bateria está descarregando.       |
| `unknown_symbol`     | `'󰂑 '`                           | O simbolo exibido quando o estado da bateria é desconhecido. |
| `empty_symbol`       | `'󰂎 '`                           | O simbolo exibido quando o estado da bateria é vazio.        |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused.                    |
| `format`             | `'[$symbol$percentage]($style) '` | O formato do módulo.                                         |
| `display`            | [link](#battery-display)          | Limite de exibição e estilo para o módulo.                   |
| `disabled`           | `false`                           | Disables the `battery` module.                               |

### Exemplo

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

The `display` configuration option is used to define when the battery indicator should be shown (threshold), which symbol would be used (symbol), and what it would like (style).
If no `display` is provided. O padrão é como mostrado:

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

The default value for the `charging_symbol` and `discharging_symbol` option is respectively the value of `battery`'s `charging_symbol` and `discharging_symbol` option.

#### Opções

The `display` option is an array of the following table.

| Opções               | Padrão       | Descrição                                                                                                 |
| -------------------- | ------------ | --------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | O limite superior para exibição.                                                                          |
| `style`              | `'red bold'` | O estilo usado para exibir quando estiver em uso.                                                         |
| `charging_symbol`    |              | Optional symbol displayed if display option is in use, defaults to battery's `charging_symbol` option.    |
| `discharging_symbol` |              | Optional symbol displayed if display option is in use, defaults to battery's `discharging_symbol` option. |

#### Exemplo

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
