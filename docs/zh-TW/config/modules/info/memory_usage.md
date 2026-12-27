# 記憶體使用量

The `memory_usage` module shows current system memory and swap usage.

預設 swap 使用量會在系統總 swap 使用量不為 0 時顯示出來。

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項          | 預設                                        | 說明                                  |
| ----------- | ----------------------------------------- | ----------------------------------- |
| `threshold` | `75`                                      | 將記憶體使用量隱藏，除非使用量超過指定值。               |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | 此模組的格式。                             |
| `符號`        | `'🐏 '`                                   | 顯示在記憶體使用量之前的符號。                     |
| `style`     | `'bold dimmed white'`                     | 這個模組的風格。                            |
| `disabled`  | `true`                                    | Disables the `memory_usage` module. |

### 變數

| 變數           | 範例            | 說明                                                                 |
| ------------ | ------------- | ------------------------------------------------------------------ |
| ram          | `31GiB/65GiB` | The usage/total RAM of the current system memory.                  |
| ram_pct      | `48%`         | The percentage of the current system memory.                       |
| swap\*\*     | `1GiB/4GiB`   | The swap memory size of the current system swap memory file.       |
| swap_pct\*\* | `77%`         | The swap memory percentage of the current system swap memory file. |
| symbol       | `🐏`          | 對應 `symbol` 選項的設定值                                                 |
| style\*      |               | 對應 `style` 選項的設定值                                                  |

\*: This variable can only be used as a part of a style string
\*\*: The SWAP file information is only displayed if detected on the current system

### 範例

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```
