# Quarto

The `quarto` module shows the current installed version of Quarto used in a project.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `_quarto.yml` file
- The current directory contains any `*.qmd` file

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'⨁ '`                               | A format string representing the symbol of Quarto                   |
| `style`             | `'bold #75AADB'`                     | モジュールのスタイルです。                                                       |
| `detect_extensions` | `['qmd']`                            | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['_quarto.yml']`                    | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `disabled`          | `false`                              | Disables the `quarto` module.                                       |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `1.4.549` | The version of `quarto` |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。
