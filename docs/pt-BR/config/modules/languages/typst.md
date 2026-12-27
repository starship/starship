# Typst

The `typst` module shows the current installed version of Typst used in a project.

Por padrão, o módulo será exibido se qualquer das seguintes condições for atendida:

- The current directory contains a `template.typ` file
- The current directory contains any `*.typ` file

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'t '`                               | A format string representing the symbol of Typst                          |
| `style`             | `'bold #0093A7'`                     | O estilo do módulo.                                                       |
| `detect_extensions` | `['typ']`                            | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['template.typ']`                   | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `disabled`          | `false`                              | Disables the `typst` module.                                              |

### Variáveis

| Variável      | Exemplo  | Descrição                                       |
| ------------- | -------- | ----------------------------------------------- |
| version       | `v0.9.0` | The version of `typst`, alias for typst_version |
| typst_version | `padrão` | The current Typst version                       |
| symbol        |          | Espelha o valor da opção `symbol`               |
| style\*       |          | Espelha o valor da opção `style`                |

\*: Esta variável só pode ser usada como parte de uma string de estilo
