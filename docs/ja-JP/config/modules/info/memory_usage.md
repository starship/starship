# メモリ使用量

The `memory_usage` module shows current system memory and swap usage.

デフォルトでは、システムスワップの合計がゼロ以外の場合、スワップ使用量が表示されます。

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション       | デフォルト                                     | 説明                                  |
| ----------- | ----------------------------------------- | ----------------------------------- |
| `threshold` | `75`                                      | この閾値を超えない限り、メモリ使用率は表示されません。         |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | module のフォーマットです。                   |
| `記号`        | `'🐏 '`                                   | メモリ使用率を表示する前に使用される記号です。             |
| `style`     | `'bold dimmed white'`                     | モジュールのスタイルです。                       |
| `disabled`  | `true`                                    | Disables the `memory_usage` module. |

### 変数

| 変数           | 設定例           | 説明                                                                 |
| ------------ | ------------- | ------------------------------------------------------------------ |
| ram          | `31GiB/65GiB` | The usage/total RAM of the current system memory.                  |
| ram_pct      | `48%`         | The percentage of the current system memory.                       |
| swap\*\*     | `1GiB/4GiB`   | The swap memory size of the current system swap memory file.       |
| swap_pct\*\* | `77%`         | The swap memory percentage of the current system swap memory file. |
| symbol       | `🐏`          | オプション `symbol` の値をミラーする                                            |
| style\*      |               | オプション `style` の値をミラーする                                             |

\*: This variable can only be used as a part of a style string
\*\*: The SWAP file information is only displayed if detected on the current system

### 設定例

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```
