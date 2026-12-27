# Elm

The `elm` module shows the currently installed version of [Elm](https://elm-lang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `elm.json` file
- The current directory contains a `elm-package.json` file
- The current directory contains a `.elm-version` file
- The current directory contains a `elm-stuff` folder
- The current directory contains `*.elm` files

### オプション

| オプション               | デフォルト                                              | 説明                                                                  |
| ------------------- | -------------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`               | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                                        | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🌳 '`                                            | Elmのシンボルを表すフォーマット文字列                                                |
| `detect_extensions` | `['elm']`                                          | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['elm.json', 'elm-package.json', '.elm-version']` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `['elm-stuff']`                                    | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'cyan bold'`                                      | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                            | Disables the `elm` module.                                          |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v0.19.1` | The version of `elm`    |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[elm]
format = 'via [ $version](cyan bold) '
```
