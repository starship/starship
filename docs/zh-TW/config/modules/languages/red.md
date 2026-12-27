# Red

By default the `red` module shows the currently installed version of [Red](https://www.red-lang.org/).
這個模組將在下列其中一個條件滿足時顯示：

- The current directory contains a file with `.red` or `.reds` extension

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🔺 '`                              | A format string representing the symbol of Red.                           |
| `detect_extensions` | `['red', 'reds']`                    | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `[]`                                 | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'red bold'`                         | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `red` module.                                                |

### 變數

| 變數      | 範例       | 說明                   |
| ------- | -------- | -------------------- |
| version | `v2.5.1` | The version of `red` |
| symbol  |          | 對應 `symbol` 選項的設定值   |
| style\* |          | 對應 `style` 選項的設定值    |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[red]
symbol = '🔴 '
```
