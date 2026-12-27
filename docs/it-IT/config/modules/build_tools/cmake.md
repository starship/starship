# CMake

The `cmake` module shows the currently installed version of [CMake](https://cmake.org/). By default the module will be activated if any of the following conditions are met:

- The current directory contains a `CMakeLists.txt` file
- The current directory contains a `CMakeCache.txt` file

### Opzioni

| Opzione             | Default                                | Descrizione                                                                       |
| ------------------- | -------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`   | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                            | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'△ '`                                 | The symbol used before the version of cmake.                                      |
| `detect_extensions` | `[]`                                   | Quali estensioni dovrebbero attivare questo modulo                                |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | Quali nomi di file dovrebbero attivare questo modulo                              |
| `detect_folders`    | `[]`                                   | Quali cartelle dovrebbero attivare questo modulo                                  |
| `style`             | `'bold blue'`                          | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                                | Disables the `cmake` module.                                                      |

### Variables

| Variable | Esempio   | Descrizione                          |
| -------- | --------- | ------------------------------------ |
| version  | `v3.17.3` | The version of cmake                 |
| symbol   |           | Mirrors the value of option `symbol` |
| style\*  |           | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string
