# COBOL / GNUCOBOL

The `cobol` module shows the currently installed version of COBOL.
Por padrão, o módulo será exibido se qualquer das seguintes condições for atendida:

- The current directory contains any files ending in `.cob` or `.COB`
- The current directory contains any files ending in `.cbl` or `.CBL`

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `símbolo`           | `'⚙️ '`                              | O simbolo usado antes de exibir a versão do COBOL.                        |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold blue'`                        | O estilo do módulo.                                                       |
| `detect_extensions` | `['cbl', 'cob', 'CBL', 'COB']`       | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `[]`                                 | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `disabled`          | `false`                              | Disables the `cobol` module.                                              |

### Variáveis

| Variável | Exemplo    | Descrição                         |
| -------- | ---------- | --------------------------------- |
| version  | `v3.1.2.0` | The version of `cobol`            |
| symbol   |            | Espelha o valor da opção `symbol` |
| style\*  |            | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo
