# Typst

The `typst` module shows the current installed version of Typst used in a project.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `template.typ` file
- The current directory contains any `*.typ` file

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'t '`                               | A format string representing the symbol of Typst                    |
| `style`             | `'bold #0093A7'`                     | モジュールのスタイルです。                                                       |
| `detect_extensions` | `['typ']`                            | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['template.typ']`                   | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `disabled`          | `false`                              | Disables the `typst` module.                                        |

### 変数

| 変数            | 設定例      | 説明                                              |
| ------------- | -------- | ----------------------------------------------- |
| version       | `v0.9.0` | The version of `typst`, alias for typst_version |
| typst_version | `デフォルト`  | 現在の Typst バージョン                                 |
| symbol        |          | オプション `symbol` の値をミラーする                         |
| style\*       |          | オプション `style` の値をミラーする                          |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。
