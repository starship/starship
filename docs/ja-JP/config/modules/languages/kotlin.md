# Kotlin

The `kotlin` module shows the currently installed version of [Kotlin](https://kotlinlang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `.kt` or a `.kts` file

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['kt', 'kts']`                      | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `記号`                | `'🅺 '`                              | Kotlinのシンボルを表すフォーマット文字列                                             |
| `style`             | `'bold blue'`                        | モジュールのスタイルです。                                                       |
| `kotlin_binary`     | `'kotlin'`                           | Starshipがバージョンを取得するときに実行するkotlinバイナリを設定します。                         |
| `disabled`          | `false`                              | Disables the `kotlin` module.                                       |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v1.4.21` | The version of `kotlin` |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[kotlin]
symbol = '🅺 '
```

```toml
# ~/.config/starship.toml

[kotlin]
# Kotlinコンパイラバイナリを使ってバージョンを確認する
kotlin_binary = 'kotlinc'
```
