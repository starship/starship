# Meson

The `meson` module shows the current Meson developer environment status.

By default the Meson project name is displayed, if `$MESON_DEVENV` is set.

### オプション

| オプション               | デフォルト                              | 説明                                                                                        |
| ------------------- | ---------------------------------- | ----------------------------------------------------------------------------------------- |
| `truncation_length` | `2^32 - 1`                         | Truncates a project name to `N` graphemes.                                                |
| `truncation_symbol` | `'…'`                              | The symbol used to indicate a project name was truncated. You can use `''` for no symbol. |
| `format`            | `'via [$symbol$project]($style) '` | module のフォーマットです。                                                                         |
| `記号`                | `'⬢ '`                             | The symbol used before displaying the project name.                                       |
| `style`             | `'blue bold'`                      | モジュールのスタイルです。                                                                             |
| `disabled`          | `false`                            | Disables the `meson` module.                                                              |

### 変数

| 変数      | 設定例        | 説明                             |
| ------- | ---------- | ------------------------------ |
| project | `starship` | The current Meson project name |
| symbol  | `🐏`       | オプション `symbol` の値をミラーする        |
| style\* |            | オプション `style` の値をミラーする         |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[meson]
disabled = false
truncation_symbol = '--'
symbol = ' '
style = 'bold dimmed green'
```
