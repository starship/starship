# Fortran

The `fortran` module shows the current compiler version of Fortran.

### Opções

| Opções              | Padrão                                                                                                                      | Descrição                                                                 |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `símbolo`           | `'🅵  '`                                                                                                                    | The symbol used before displaying the version of Fortran.                 |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                                                                | O formato do módulo.                                                      |
| `version_format`    | `'${raw}'`                                                                                                                  | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold purple'`                                                                                                             | O estilo do módulo.                                                       |
| `detect_extensions` | `['f', 'F', 'for', 'FOR', 'ftn', 'FTN', 'f77', 'F77', 'f90', 'F90', 'f95', 'F95','f03', 'F03', 'f08', 'F08', 'f18', 'F18']` | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['fpm.toml']`                                                                                                              | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                                                                                                        | Quais pastas devem ativar este módulo.                                    |
| `comandos`          | `[ [ 'gfortran', '--version' ], [ 'flang', '--version' ], [ 'flang-new', '--version' ] ]`                                   | Como detectar qual é o compilador                                         |
| `disabled`          | `false`                                                                                                                     | Disables the `fortran` module.                                            |

### Variáveis

| Variável | Exemplo  | Descrição                           |
| -------- | -------- | ----------------------------------- |
| name     | gfortran | O nome do compilador                |
| version  | `14.2.0` | The version of the Fortran compiler |
| symbol   |          | Espelha o valor da opção `symbol`   |
| style\*  |          | Espelha o valor da opção `style`    |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Comandos

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['myfortran', '--version']`. Starship tentará executar cada comando até que obtenha um resultado no STDOUT.

If a Fortran compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/).
