# CMake

The `cmake` module shows the currently installed version of [CMake](https://cmake.org/). Por padrão o módulo será ativo se qualquer das condições a seguir for atendida:

- The current directory contains a `CMakeLists.txt` file
- The current directory contains a `CMakeCache.txt` file

### Opções

| Opções              | Padrão                                 | Descrição                                                                 |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`   | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                            | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'△ '`                                 | O simbolo usado antes da versão do cmake.                                 |
| `detect_extensions` | `[]`                                   | Quais extensões devem acionar este módulo                                 |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | []                                                                        |
| `detect_folders`    | `[]`                                   | Quais pastas devem ativar este módulo                                     |
| `style`             | `'bold blue'`                          | O estilo do módulo.                                                       |
| `disabled`          | `false`                                | Disables the `cmake` module.                                              |

### Variáveis

| Variável | Exemplo   | Descrição                         |
| -------- | --------- | --------------------------------- |
| version  | `v3.17.3` | A versão do cmake                 |
| symbol   |           | Espelha o valor da opção `symbol` |
| style\*  |           | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo
