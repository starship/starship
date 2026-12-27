# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/) The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### Opzioni

| Opzione             | Default                             | Descrizione                                                                       |
| ------------------- | ----------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'S '`                              | A format string representing the symbol of Solidity                               |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                                |
| `detect_extensions` | `['sol']`                           | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `[]`                                | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'bold blue'`                       | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                             | Disables this module.                                                             |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v0.8.1` | The version of `solidity`            |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
