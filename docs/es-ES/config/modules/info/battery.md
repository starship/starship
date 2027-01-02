# Battery

The `battery` module shows how charged the device's battery is and its current charging status.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### Opciones

| Opción               | Predeterminado                    | Descripción                                                              |
| -------------------- | --------------------------------- | ------------------------------------------------------------------------ |
| `full_symbol`        | `'󰁹 '`                           | Se muestra cuando la batería está cargada.                               |
| `charging_symbol`    | `'󰂄 '`                           | Se muestra cuando la batería se está cargando.                           |
| `discharging_symbol` | `'󰂃 '`                           | Se muestra cuando la batería se está descargando.                        |
| `unknown_symbol`     | `'󰂑 '`                           | El símbolo que se muestra cuando el estado de la batería es desconocido. |
| `empty_symbol`       | `'󰂎 '`                           | El símbolo que se muestra cuando el estado de la batería está vacío.     |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused.                                |
| `format`             | `'[$symbol$percentage]($style) '` | El formato del módulo.                                                   |
| `display`            | [link](#battery-display)          | Define cuándo mostrar el indicador y el estilo.                          |
| `disabled`           | `false`                           | Disables the `battery` module.                                           |

### Ejemplo

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

The `display` configuration option is used to define when the battery indicator should be shown (threshold), which symbol would be used (symbol), and what it would like (style).
If no `display` is provided. El valor predeterminado es el siguiente:

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

The default value for the `charging_symbol` and `discharging_symbol` option is respectively the value of `battery`'s `charging_symbol` and `discharging_symbol` option.

#### Opciones

The `display` option is an array of the following table.

| Opción               | Predeterminado | Descripción                                                                                               |
| -------------------- | -------------- | --------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`           | El umbral para la opción de visualización.                                                                |
| `style`              | `'red bold'`   | El estilo usado cuando si la opción <0>display</0> está activa.                                           |
| `charging_symbol`    |                | Optional symbol displayed if display option is in use, defaults to battery's `charging_symbol` option.    |
| `discharging_symbol` |                | Optional symbol displayed if display option is in use, defaults to battery's `discharging_symbol` option. |

#### Ejemplo

```toml
[[battery.display]] # estilo 'bold red' y símbolo de descarga cuando la capacidad está entre 0% y 10%
threshold = 10
style = 'bold red'

[[battery.display]] # estilo 'bold yellow' y símbolo 💦 cuando la capacidad está entre 10% y 30%
threshold = 30
style = 'bold yellow'
discharging_symbol = '💦 '

# cuando la capacidad es superior al 30%, el indicador de batería no se mostrará
```
