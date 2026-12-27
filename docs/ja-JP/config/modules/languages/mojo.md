# Mojo

The `mojo` module shows the current version of [Mojo programming language](https://www.modular.com/mojo) installed

### オプション

| オプション               | デフォルト                                 | 説明                                                     |
| ------------------- | ------------------------------------- | ------------------------------------------------------ |
| `format`            | `'with [$symbol($version )]($style)'` | module のフォーマットです。                                      |
| `記号`                | `'🔥 '`                               | The symbol used before displaying the version of Mojo. |
| `style`             | `'bold 208'`                          | モジュールのスタイルです。                                          |
| `disabled`          | `false`                               | Disables the `mojo` module.                            |
| `detect_extensions` | `['mojo', '🔥']`                      | どの拡張子がこのモジュールをアクティブにするか                                |
| `detect_files`      | `[]`                                  | どのファイル名がこのモジュールをアクティブにするか                              |
| `detect_folders`    | `[]`                                  | どのフォルダーがこのモジュールをアクティブにするか                              |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `24.4.0` | The version of `mojo`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[mojo]
format = 'via [mojo ($version )($hash )]($style)'
```
