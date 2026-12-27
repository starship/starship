# PureScript

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `spago.dhall` file
- The current directory contains a `spago.yaml` file
- The current directory contains a `spago.lock` file
- The current directory contains a file with the `.purs` extension

### オプション

| オプション               | デフォルト                                         | 説明                                                                  |
| ------------------- | --------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`          | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                                   | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'<=> '`                                      | The symbol used before displaying the version of PureScript.        |
| `detect_extensions` | `['purs']`                                    | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                          | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold white'`                                | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                       | Disables the `purescript` module.                                   |

### 変数

| 変数      | 設定例      | 説明                          |
| ------- | -------- | --------------------------- |
| version | `0.13.5` | The version of `purescript` |
| symbol  |          | オプション `symbol` の値をミラーする     |
| style\* |          | オプション `style` の値をミラーする      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```
