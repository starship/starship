# Fortran

The `fortran` module shows the current compiler version of Fortran.

### オプション

| オプション               | デフォルト                                                                                                                       | 説明                                                                  |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `記号`                | `'🅵  '`                                                                                                                    | The symbol used before displaying the version of Fortran.           |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                                                                | module のフォーマットです。                                                   |
| `version_format`    | `'${raw}'`                                                                                                                  | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold purple'`                                                                                                             | モジュールのスタイルです。                                                       |
| `detect_extensions` | `['f', 'F', 'for', 'FOR', 'ftn', 'FTN', 'f77', 'F77', 'f90', 'F90', 'f95', 'F95','f03', 'F03', 'f08', 'F08', 'f18', 'F18']` | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['fpm.toml']`                                                                                                              | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                                                                                                        | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `commands`          | `[ [ 'gfortran', '--version' ], [ 'flang', '--version' ], [ 'flang-new', '--version' ] ]`                                   | コンパイラを検出する方法                                                        |
| `disabled`          | `false`                                                                                                                     | Disables the `fortran` module.                                      |

### 変数

| 変数      | 設定例      | 説明                                  |
| ------- | -------- | ----------------------------------- |
| name    | gfortran | コンパイラ名                              |
| version | `14.2.0` | The version of the Fortran compiler |
| symbol  |          | オプション `symbol` の値をミラーする             |
| style\* |          | オプション `style` の値をミラーする              |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['myfortran', '--version']`. StarshipはSTDOUTから結果が得られるまで各コマンドを実行を試みます。

If a Fortran compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/).
