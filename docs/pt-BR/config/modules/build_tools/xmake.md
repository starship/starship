# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). Por padrão o módulo será ativo se qualquer das condições a seguir for atendida:

- The current directory contains a `xmake.lua` file

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'△ '`                               | The symbol used before the version of xmake.                              |
| `detect_extensions` | `[]`                                 | Quais extensões devem acionar este módulo                                 |
| `detect_files`      | `['xmake.lua']`                      | []                                                                        |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo                                     |
| `style`             | `'bold green'`                       | O estilo do módulo.                                                       |
| `disabled`          | `false`                              | Disables the `xmake` module.                                              |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v2.9.5` | The version of xmake              |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo
