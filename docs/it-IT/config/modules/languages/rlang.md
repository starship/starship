# R

The `rlang` module shows the currently installed version of [R](https://www.r-project.org/). The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.R` extension.
- The current directory contains a file with the `.Rd` extension.
- The current directory contains a file with the `.Rmd` extension.
- The current directory contains a file with the `.Rproj` extension.
- The current directory contains a file with the `.Rsx` extension.
- The current directory contains a `DESCRIPTION` file
- The current directory contains a `.Rproj.user` folder

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'📐 '`                              | A format string representing the symbol of R.                                     |
| `style`             | `'blu grassetto'`                    | Lo stile per il modulo.                                                           |
| `detect_extensions` | `['R', 'Rd', 'Rmd', 'Rproj', 'Rsx']` | Quali estensioni dovrebbero attivare questo modulo                                |
| `detect_files`      | `['DESCRIPTION']`                    | Quali nomi di file dovrebbero attivare questo modulo                              |
| `detect_folders`    | `['.Rproj.user']`                    | Quali cartelle dovrebbero attivare questo modulo                                  |
| `disabled`          | `false`                              | Disables the `rlang` module.                                                      |

### Variables

| Variable | Esempio           | Descrizione                          |
| -------- | ----------------- | ------------------------------------ |
| version  | `v4.0.5`          | The version of `R`                   |
| symbol   |                   | Mirrors the value of option `symbol` |
| style    | `'blu grassetto'` | Mirrors the value of option `style`  |

### Esempio

```toml
# ~/.config/starship.toml

[rlang]
format = 'with [📐 $version](blue bold) '
```
