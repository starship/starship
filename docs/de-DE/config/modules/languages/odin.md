# Odin

The `odin` module shows the currently installed version of [Odin](https://odin-lang.org/). By default the module will be shown if the current directory contains a `.odin` file.

### Optionen

| Option              | Standartwert                         | Beschreibung                                           |
| ------------------- | ------------------------------------ | ------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Das Format für das Modul.                              |
| `show_commit`       | `false`                              | Shows the commit as part of the version.               |
| `Symbol`            | `'Ø '`                               | The symbol used before displaying the version of Odin. |
| `style`             | `'bold bright-blue'`                 | Stil für dieses Modul.                                 |
| `disabled`          | `false`                              | Disables the `odin` module.                            |
| `detect_extensions` | `['odin']`                           | Which extensions should trigger this module.           |
| `detect_files`      | `[]`                                 | Which filenames should trigger this module.            |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module.              |

### Variables

| Variable | Beispiel      | Beschreibung                          |
| -------- | ------------- | ------------------------------------- |
| version  | `dev-2024-03` | The version of `odin`                 |
| Symbol   |               | Spiegelt den Wert der Option `symbol` |
| style\*  |               | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[odin]
format = 'via [󰹩 ($version )]($style)'
show_commit = true
```
