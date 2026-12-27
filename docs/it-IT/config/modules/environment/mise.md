# Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP] This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opzioni

| Opzione             | Default                                                              | Descrizione                                           |
| ------------------- | -------------------------------------------------------------------- | ----------------------------------------------------- |
| `symbol`            | `'mise '`                                                            | The symbol used before displaying _mise_ health.      |
| `style`             | `'bold purple'`                                                      | Lo stile per il modulo.                               |
| `format`            | `'on [$symbol$health]($style) '`                                     | The format for the module.                            |
| `detect_extensions` | `[]`                                                                 | Quali estensioni dovrebbero attivare questo modulo.   |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | Quali nomi di file dovrebbero attivare questo modulo. |
| `detect_folders`    | `['.mise']`                                                          | Quali cartelle dovrebbero attivare questo modulo.     |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.         |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.       |
| `disabled`          | `true`                                                               | Disables the `mise` module.                           |

### Variables

| Variable | Esempio   | Descrizione                          |
| -------- | --------- | ------------------------------------ |
| health   | `healthy` | The health of _mise_                 |
| symbol   |           | Mirrors the value of option `symbol` |
| style\*  |           | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```
