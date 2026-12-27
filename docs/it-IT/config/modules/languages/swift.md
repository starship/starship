# Swift

By default the `swift` module shows the currently installed version of [Swift](https://swift.org/).
The module will be shown if any of the following conditions are met:

- The current directory contains a `Package.swift` file
- The current directory contains a file with the `.swift` extension

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'🐦 '`                              | A format string representing the symbol of Swift                                  |
| `detect_extensions` | `['swift']`                          | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['Package.swift']`                  | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'bold 202'`                         | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                              | Disables the `swift` module.                                                      |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v5.2.4` | The version of `swift`               |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[swift]
format = 'via [🏎  $version](red bold)'
```
