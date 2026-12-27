# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). By default the module will be activated if any of the following conditions are met:

- The current directory contains a `xmake.lua` file

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'△ '`                               | The symbol used before the version of xmake.                                      |
| `detect_extensions` | `[]`                                 | Quali estensioni dovrebbero attivare questo modulo                                |
| `detect_files`      | `['xmake.lua']`                      | Quali nomi di file dovrebbero attivare questo modulo                              |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo                                  |
| `style`             | `'bold green'`                       | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                              | Disables the `xmake` module.                                                      |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v2.9.5` | The version of xmake                 |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string
