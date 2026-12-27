# Quarto

The `quarto` module shows the current installed version of Quarto used in a project.

Por padrão, o módulo será exibido se qualquer das seguintes condições for atendida:

- The current directory contains a `_quarto.yml` file
- The current directory contains any `*.qmd` file

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'⨁ '`                               | A format string representing the symbol of Quarto                         |
| `style`             | `'bold #75AADB'`                     | O estilo do módulo.                                                       |
| `detect_extensions` | `['qmd']`                            | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['_quarto.yml']`                    | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `disabled`          | `false`                              | Disables the `quarto` module.                                             |

### Variáveis

| Variável | Exemplo   | Descrição                         |
| -------- | --------- | --------------------------------- |
| version  | `1.4.549` | The version of `quarto`           |
| symbol   |           | Espelha o valor da opção `symbol` |
| style\*  |           | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo
