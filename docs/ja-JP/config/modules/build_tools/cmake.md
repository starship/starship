# CMake

The `cmake` module shows the currently installed version of [CMake](https://cmake.org/). デフォルトでは次のいずれかの条件が満たされると、モジュールがアクティブになります。

- The current directory contains a `CMakeLists.txt` file
- The current directory contains a `CMakeCache.txt` file

### オプション

| オプション               | デフォルト                                  | 説明                                                                  |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`   | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                            | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'△ '`                                 | cmakeのバージョンの前に使用される記号                                               |
| `detect_extensions` | `[]`                                   | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                   | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold blue'`                          | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                | Disables the `cmake` module.                                        |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v3.17.3` | cmake のバージョン            |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。
