# Odin

The `odin` module shows the currently installed version of [Odin](https://odin-lang.org/). By default the module will be shown if the current directory contains a `.odin` file.

### 選項

| 選項                  | 預設                                   | 說明                                                     |
| ------------------- | ------------------------------------ | ------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                |
| `show_commit`       | `false`                              | Shows the commit as part of the version.               |
| `符號`                | `'Ø '`                               | The symbol used before displaying the version of Odin. |
| `style`             | `'bold bright-blue'`                 | 這個模組的風格。                                               |
| `disabled`          | `false`                              | Disables the `odin` module.                            |
| `detect_extensions` | `['odin']`                           | 應觸發此模組的副檔名。                                            |
| `detect_files`      | `[]`                                 | 應觸發此模組的檔案名稱。                                           |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                          |

### 變數

| 變數      | 範例            | 說明                    |
| ------- | ------------- | --------------------- |
| version | `dev-2024-03` | The version of `odin` |
| symbol  |               | 對應 `symbol` 選項的設定值    |
| style\* |               | 對應 `style` 選項的設定值     |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[odin]
format = 'via [󰹩 ($version )]($style)'
show_commit = true
```
