# Nim

The `nim` module shows the currently installed version of [Nim](https://nim-lang.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `nim.cfg` file
- The current directory contains a file with the `.nim` extension
- The current directory contains a file with the `.nims` extension
- The current directory contains a file with the `.nimble` extension

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module                                                         |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'👑 '`                              | The symbol used before displaying the version of Nim.                             |
| `detect_extensions` | `['nim', 'nims', 'nimble']`          | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['nim.cfg']`                        | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'bold yellow'`                      | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                              | Disables the `nim` module.                                                        |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v1.2.0` | The version of `nimc`                |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[nim]
style = 'yellow'
symbol = '🎣 '
```
