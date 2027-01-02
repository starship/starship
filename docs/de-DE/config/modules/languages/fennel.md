# Fennel

The `fennel` module shows the currently installed version of [Fennel](https://fennel-lang.org).
When enabled, the module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.fnl` extension

> [!WARNING]
> The legacy `detect_extentions` typo alias has been removed. Use `detect_extensions` instead.

> [!TIP] This module is disabled by default.
> Setze in deiner Konfiguration `disabled` auf `false` um es zu aktivieren.

### Optionen

| Option              | Standartwert                         | Beschreibung                                                              |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Das Format für das Modul.                                                 |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `Symbol`            | `'🧅 '`                              | The symbol used before displaying the version of fennel.                  |
| `style`             | `'bold green'`                       | Stil für dieses Modul.                                                    |
| `detect_extensions` | `['fnl']`                            | Which extensions should trigger this module.                              |
| `detect_files`      | `[]`                                 | Which filenames should trigger this module.                               |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module.                                 |
| `disabled`          | `true`                               | Disables the `fennel` module.                                             |

### Variables

| Variable | Beispiel | Beschreibung                          |
| -------- | -------- | ------------------------------------- |
| version  | `v1.2.1` | The version of `fennel`               |
| Symbol   |          | Spiegelt den Wert der Option `symbol` |
| style\*  |          | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[fennel]
disabled = false
symbol = '⫰ '
```
