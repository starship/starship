# Mojo

The `mojo` module shows the current version of [Mojo programming language](https://www.modular.com/mojo) installed

### 選項

| 選項                  | 預設                                    | 說明                          |
| ------------------- | ------------------------------------- | --------------------------- |
| `format`            | `'with [$symbol($version )]($style)'` | 此模組的格式。                     |
| `符號`                | `'🔥 '`                               | 顯示在 Mojo 版本之前的符號。           |
| `style`             | `'bold 208'`                          | 這個模組的風格。                    |
| `disabled`          | `false`                               | Disables the `mojo` module. |
| `detect_extensions` | `['mojo', '🔥']`                      | 應觸發此模組的副檔名。                 |
| `detect_files`      | `[]`                                  | 應觸發此模組的檔案名稱。                |
| `detect_folders`    | `[]`                                  | 應觸發此模組的資料夾名稱。               |

### 變數

| 變數      | 範例       | 說明                    |
| ------- | -------- | --------------------- |
| version | `24.4.0` | The version of `mojo` |
| symbol  |          | 對應 `symbol` 選項的設定值    |
| style\* |          | 對應 `style` 選項的設定值     |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[mojo]
format = 'via [mojo ($version )($hash )]($style)'
```
