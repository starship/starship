# Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                                                                | 説明                                               |
| ------------------- | -------------------------------------------------------------------- | ------------------------------------------------ |
| `記号`                | `'mise '`                                                            | The symbol used before displaying _mise_ health. |
| `style`             | `'bold purple'`                                                      | モジュールのスタイルです。                                    |
| `format`            | `'on [$symbol$health]($style) '`                                     | module のフォーマットです。                                |
| `detect_extensions` | `[]`                                                                 | どの拡張子がこのモジュールをアクティブにするか                          |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | どのファイル名がこのモジュールをアクティブにするか                        |
| `detect_folders`    | `['.mise']`                                                          | どのフォルダーがこのモジュールをアクティブにするか                        |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.    |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.  |
| `disabled`          | `true`                                                               | Disables the `mise` module.                      |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| health  | `healthy` | The health of _mise_    |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```
