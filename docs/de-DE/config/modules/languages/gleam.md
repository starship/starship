# Gleam

The `gleam` module shows the currently installed version of [Gleam](https://gleam.run/).
By default the module will be shown if any of the following conditions are met:

- Das aktuelle Verzeichnis enthält eine `gleam.toml`-Datei
- The current directory contains a file with the `.gleam` extension

### Optionen

| Option              | Standartwert                         | Beschreibung                                                              |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Das Format für das Modul.                                                 |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `Symbol`            | `'⭐ '`                               | A format string representing the symbol of Gleam.                         |
| `detect_extensions` | `['gleam']`                          | Which extensions should trigger this module.                              |
| `detect_files`      | `['gleam.toml']`                     | Which filenames should trigger this module.                               |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module.                                 |
| `style`             | `'bold #FFAFF3'`                     | Stil für dieses Modul.                                                    |
| `disabled`          | `false`                              | Disables the `gleam` module.                                              |

### Variables

| Variable | Beispiel | Beschreibung                          |
| -------- | -------- | ------------------------------------- |
| version  | `v1.0.0` | The version of `gleam`                |
| Symbol   |          | Spiegelt den Wert der Option `symbol` |
| style\*  |          | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[gleam]
format = 'via [⭐ $version](bold red) '
```
