# COBOL / GNUCOBOL

The `cobol` module shows the currently installed version of COBOL.
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains any files ending in `.cob` or `.COB`
- The current directory contains any files ending in `.cbl` or `.CBL`

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `記号`                | `'⚙️ '`                              | COBOLのバージョンを表示する前に使用される記号です。                                        |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold blue'`                        | モジュールのスタイルです。                                                       |
| `detect_extensions` | `['cbl', 'cob', 'CBL', 'COB']`       | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `disabled`          | `false`                              | Disables the `cobol` module.                                        |

### 変数

| 変数      | 設定例        | 説明                      |
| ------- | ---------- | ----------------------- |
| version | `v3.1.2.0` | The version of `cobol`  |
| symbol  |            | オプション `symbol` の値をミラーする |
| style\* |            | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。
