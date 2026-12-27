# Fortran

The `fortran` module shows the current compiler version of Fortran.

### 選項

| 選項                  | 預設                                                                                                                          | 說明                                                                        |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `符號`                | `'🅵  '`                                                                                                                    | The symbol used before displaying the version of Fortran.                 |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                                                                | 此模組的格式。                                                                   |
| `version_format`    | `'${raw}'`                                                                                                                  | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold purple'`                                                                                                             | 這個模組的風格。                                                                  |
| `detect_extensions` | `['f', 'F', 'for', 'FOR', 'ftn', 'FTN', 'f77', 'F77', 'f90', 'F90', 'f95', 'F95','f03', 'F03', 'f08', 'F08', 'f18', 'F18']` | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['fpm.toml']`                                                                                                              | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                                                                                                        | 應觸發此模組的資料夾名稱。                                                             |
| `commands`          | `[ [ 'gfortran', '--version' ], [ 'flang', '--version' ], [ 'flang-new', '--version' ] ]`                                   | 辨識編譯器的方法 (指令)。                                                            |
| `disabled`          | `false`                                                                                                                     | Disables the `fortran` module.                                            |

### 變數

| 變數      | 範例       | 說明                                  |
| ------- | -------- | ----------------------------------- |
| name    | gfortran | 編譯器的名稱                              |
| version | `14.2.0` | The version of the Fortran compiler |
| symbol  |          | 對應 `symbol` 選項的設定值                  |
| style\* |          | 對應 `style` 選項的設定值                   |

\*: 此變數僅能用於 style 字串的一部分

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['myfortran', '--version']`. Starship will try executing each command until it gets a result on STDOUT.

If a Fortran compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/).
