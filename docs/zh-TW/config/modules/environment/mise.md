# Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項                  | 預設                                                                   | 說明                                               |
| ------------------- | -------------------------------------------------------------------- | ------------------------------------------------ |
| `符號`                | `'mise '`                                                            | The symbol used before displaying _mise_ health. |
| `style`             | `'bold purple'`                                                      | 這個模組的風格。                                         |
| `format`            | `'on [$symbol$health]($style) '`                                     | 此模組的格式。                                          |
| `detect_extensions` | `[]`                                                                 | 應觸發此模組的副檔名。                                      |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | 應觸發此模組的檔案名稱。                                     |
| `detect_folders`    | `['.mise']`                                                          | 應觸發此模組的資料夾名稱。                                    |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.    |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.  |
| `disabled`          | `true`                                                               | Disables the `mise` module.                      |

### 變數

| 變數      | 範例        | 說明                   |
| ------- | --------- | -------------------- |
| health  | `healthy` | The health of _mise_ |
| symbol  |           | 對應 `symbol` 選項的設定值   |
| style\* |           | 對應 `style` 選項的設定值    |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```
