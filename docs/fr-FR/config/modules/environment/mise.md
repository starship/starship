# Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Options

| Option              | Défaut                                                               | Description                                      |
| ------------------- | -------------------------------------------------------------------- | ------------------------------------------------ |
| `symbole`           | `'mise '`                                                            | The symbol used before displaying _mise_ health. |
| `style`             | `'bold purple'`                                                      | Le style pour le module.                         |
| `format`            | `'on [$symbol$health]($style) '`                                     | Format du module.                                |
| `detect_extensions` | `[]`                                                                 | Les extensions qui déclenchent ce module.        |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | Les fichiers qui activent ce module.             |
| `detect_folders`    | `['.mise']`                                                          | Les dossiers qui activent ce module.             |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.    |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.  |
| `disabled`          | `true`                                                               | Disables the `mise` module.                      |

### Variables

| Variable | Exemple   | Description                            |
| -------- | --------- | -------------------------------------- |
| health   | `healthy` | The health of _mise_                   |
| symbole  |           | Reflète la valeur de l'option `symbol` |
| style\*  |           | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```
