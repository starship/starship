# Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opciones

| Opción              | Predeterminado                                                       | Descripción                                          |
| ------------------- | -------------------------------------------------------------------- | ---------------------------------------------------- |
| `simbol`            | `'mise '`                                                            | The symbol used before displaying _mise_ health.     |
| `style`             | `'bold purple'`                                                      | El estilo del módulo.                                |
| `format`            | `'on [$symbol$health]($style) '`                                     | El formato del módulo.                               |
| `detect_extensions` | `[]`                                                                 | Qué extensiones deberían activar este módulo.        |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | Qué nombres de archivo deberían activar este módulo. |
| `detect_folders`    | `['.mise']`                                                          | Qué carpetas deberían activar este módulo.           |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.        |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.      |
| `disabled`          | `true`                                                               | Disables the `mise` module.                          |

### Variables

| Variable | Ejemplo   | Descripción                            |
| -------- | --------- | -------------------------------------- |
| health   | `healthy` | The health of _mise_                   |
| symbol   |           | Refleja el valor de la opción `symbol` |
| style\*  |           | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```
