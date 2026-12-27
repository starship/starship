# Gleam

The `gleam` module shows the currently installed version of [Gleam](https://gleam.run/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `gleam.toml` file
- The current directory contains a file with the `.gleam` extension

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'⭐ '`                               | 用來表示 Gleam 符號的格式化字串                                                       |
| `detect_extensions` | `['gleam']`                          | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['gleam.toml']`                     | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold #FFAFF3'`                     | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `gleam` module.                                              |

### 變數

| 變數      | 範例       | 說明                     |
| ------- | -------- | ---------------------- |
| version | `v1.0.0` | The version of `gleam` |
| symbol  |          | 對應 `symbol` 選項的設定值     |
| style\* |          | 對應 `style` 選項的設定值      |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[gleam]
format = 'via [⭐ $version](bold red) '
```
