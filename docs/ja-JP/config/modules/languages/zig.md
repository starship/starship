# Zig

By default the `zig` module shows the currently installed version of [Zig](https://ziglang.org/).
次の条件のいずれかが満たされると、モジュールが表示されます:

- The current directory contains a `.zig` file

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'↯ '`                               | Zig のバージョンの前に表示されるシンボルです。                                           |
| `style`             | `'bold yellow'`                      | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                              | Disables the `zig` module.                                          |
| `detect_extensions` | `['zig']`                            | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v0.6.0` | The version of `zig`    |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[zig]
symbol = '⚡️ '
```
