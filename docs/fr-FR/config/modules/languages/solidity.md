# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/)
The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### Options

| Option              | Défaut                              | Description                                                                    |
| ------------------- | ----------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version)]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'S '`                              | A format string representing the symbol of Solidity                            |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                             |
| `detect_extensions` | `['sol']`                           | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `[]`                                | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold blue'`                       | Le style pour le module.                                                       |
| `disabled`          | `false`                             | Disables this module.                                                          |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v0.8.1` | The version of `solidity`              |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
