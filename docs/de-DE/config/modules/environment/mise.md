# Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP] This module is disabled by default.
> Setze in deiner Konfiguration `disabled` auf `false` um es zu aktivieren.

### Optionen

| Option              | Standartwert                                                         | Beschreibung                                     |
| ------------------- | -------------------------------------------------------------------- | ------------------------------------------------ |
| `Symbol`            | `'mise '`                                                            | The symbol used before displaying _mise_ health. |
| `style`             | `'bold purple'`                                                      | Stil für dieses Modul.                           |
| `format`            | `'on [$symbol$health]($style) '`                                     | Das Format für das Modul.                        |
| `detect_extensions` | `[]`                                                                 | Which extensions should trigger this module.     |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | Which filenames should trigger this module.      |
| `detect_folders`    | `['.mise']`                                                          | Which folders should trigger this module.        |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.    |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.  |
| `disabled`          | `true`                                                               | Disables the `mise` module.                      |

### Variables

| Variable | Beispiel  | Beschreibung                          |
| -------- | --------- | ------------------------------------- |
| health   | `healthy` | The health of _mise_                  |
| Symbol   |           | Spiegelt den Wert der Option `symbol` |
| style\*  |           | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```
