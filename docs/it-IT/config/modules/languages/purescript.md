# PureScript

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `spago.dhall` file
- The current directory contains a `spago.yaml` file
- The current directory contains a `spago.lock` file
- The current directory contains a file with the `.purs` extension

### Opzioni

| Opzione             | Default                                       | Descrizione                                                                       |
| ------------------- | --------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`          | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                                   | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'<=> '`                                      | The symbol used before displaying the version of PureScript.                      |
| `detect_extensions` | `['purs']`                                    | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                          | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'bold white'`                                | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                                       | Disables the `purescript` module.                                                 |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `0.13.5` | The version of `purescript`          |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```
