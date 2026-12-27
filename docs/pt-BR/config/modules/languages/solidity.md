# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/)
The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### Opções

| Opções              | Padrão                              | Descrição                                                                 |
| ------------------- | ----------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'S '`                              | A format string representing the symbol of Solidity                       |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                        |
| `detect_extensions` | `['sol']`                           | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `[]`                                | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold blue'`                       | O estilo do módulo.                                                       |
| `disabled`          | `false`                             | Disables this module.                                                     |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v0.8.1` | The version of `solidity`         |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
