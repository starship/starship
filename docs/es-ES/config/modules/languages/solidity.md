# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/)
The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### Opciones

| Opción              | Predeterminado                      | Descripción                                                                  |
| ------------------- | ----------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'S '`                              | A format string representing the symbol of Solidity                          |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                           |
| `detect_extensions` | `['sol']`                           | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `[]`                                | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold blue'`                       | El estilo del módulo.                                                        |
| `disabled`          | `false`                             | Disables this module.                                                        |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v0.8.1` | The version of `solidity`              |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
