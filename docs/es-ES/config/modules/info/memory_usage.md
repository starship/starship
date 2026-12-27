# Uso de la memoria

The `memory_usage` module shows current system memory and swap usage.

Por defecto, el uso de la memoria de intercambio se muestra si no es cero.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opciones

| Opción      | Predeterminado                            | Descripción                                                   |
| ----------- | ----------------------------------------- | ------------------------------------------------------------- |
| `threshold` | `75`                                      | Ocultar el uso de memoria a menos que supere este porcentaje. |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | El formato del módulo.                                        |
| `simbol`    | `'🐏 '`                                   | El símbolo usado antes de mostrar el uso de memoria.          |
| `style`     | `'bold dimmed white'`                     | El estilo del módulo.                                         |
| `disabled`  | `true`                                    | Disables the `memory_usage` module.                           |

### Variables

| Variable     | Ejemplo       | Descripción                                                                        |
| ------------ | ------------- | ---------------------------------------------------------------------------------- |
| ram          | `31GiB/65GiB` | La memoria RAM usada/total del sistema actual.                                     |
| ram_pct      | `48%`         | El porcentaje de la memoria actual del sistema.                                    |
| swap\*\*     | `1GiB/4GiB`   | El tamaño de la memoria de intercambio del archivo de memoria del sistema actual.  |
| swap_pct\*\* | `77%`         | El porcentaje de memoria de intercambio del archivo de memoria del sistema actual. |
| symbol       | `🐏`          | Refleja el valor de la opción `symbol`                                             |
| style\*      |               | Refleja el valor de la opción `style`                                              |

\*: Está variable solo puede utilizarse como parte de una cadena de estilo
\*\*: La información del archivo SWAP solo se muestra si se detecta en el sistema actual

### Ejemplo

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```
