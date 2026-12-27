# Gleam

The `gleam` module shows the currently installed version of [Gleam](https://gleam.run/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `gleam.toml` file
- The current directory contains a file with the `.gleam` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'⭐ '`                               | A format string representing the symbol of Gleam.                   |
| `detect_extensions` | `['gleam']`                          | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['gleam.toml']`                     | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold #FFAFF3'`                     | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                              | Disables the `gleam` module.                                        |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v1.0.0` | The version of `gleam`  |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[gleam]
format = 'via [⭐ $version](bold red) '
```
