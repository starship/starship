# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/) The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### Optionen

| Option              | Standartwert                        | Beschreibung                                                              |
| ------------------- | ----------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | Das Format für das Modul.                                                 |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `Symbol`            | `'S '`                              | A format string representing the symbol of Solidity                       |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                        |
| `detect_extensions` | `['sol']`                           | Which extensions should trigger this module.                              |
| `detect_files`      | `[]`                                | Which filenames should trigger this module.                               |
| `detect_folders`    | `[]`                                | Which folders should trigger this module.                                 |
| `style`             | `'bold blue'`                       | Stil für dieses Modul.                                                    |
| `disabled`          | `false`                             | Disables this module.                                                     |

### Variables

| Variable | Beispiel | Beschreibung                          |
| -------- | -------- | ------------------------------------- |
| version  | `v0.8.1` | The version of `solidity`             |
| Symbol   |          | Spiegelt den Wert der Option `symbol` |
| style\*  |          | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
