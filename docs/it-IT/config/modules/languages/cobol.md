# COBOL / GNUCOBOL

The `cobol` module shows the currently installed version of COBOL.
By default, the module will be shown if any of the following conditions are met:

- The current directory contains any files ending in `.cob` or `.COB`
- The current directory contains any files ending in `.cbl` or `.CBL`

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `symbol`            | `'⚙️ '`                              | The symbol used before displaying the version of COBOL.                           |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `style`             | `'bold blue'`                        | Lo stile per il modulo.                                                           |
| `detect_extensions` | `['cbl', 'cob', 'CBL', 'COB']`       | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `[]`                                 | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `disabled`          | `false`                              | Disables the `cobol` module.                                                      |

### Variables

| Variable | Esempio    | Descrizione                          |
| -------- | ---------- | ------------------------------------ |
| version  | `v3.1.2.0` | The version of `cobol`               |
| symbol   |            | Mirrors the value of option `symbol` |
| style\*  |            | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string
