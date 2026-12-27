# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### オプション

| オプション               | デフォルト                                    | 説明                                                                  |
| ------------------- | ---------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                              | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `['.metals']`                            | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `記号`                | `'🆂 '`                                  | A format string representing the symbol of Scala.                   |
| `style`             | `'red bold'`                             | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                  | Disables the `scala` module.                                        |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `2.13.5` | The version of `scala`  |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
