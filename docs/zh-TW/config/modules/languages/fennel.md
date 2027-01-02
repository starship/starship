# Fennel

The `fennel` module shows the currently installed version of [Fennel](https://fennel-lang.org).
When enabled, the module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.fnl` extension

> [!WARNING]
> The legacy `detect_extentions` typo alias has been removed. Use `detect_extensions` instead.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🧅 '`                              | The symbol used before displaying the version of fennel.                  |
| `style`             | `'bold green'`                       | 這個模組的風格。                                                                  |
| `detect_extensions` | `['fnl']`                            | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `[]`                                 | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `disabled`          | `true`                               | Disables the `fennel` module.                                             |

### 變數

| 變數      | 範例       | 說明                      |
| ------- | -------- | ----------------------- |
| version | `v1.2.1` | The version of `fennel` |
| symbol  |          | 對應 `symbol` 選項的設定值      |
| style\* |          | 對應 `style` 選項的設定值       |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[fennel]
disabled = false
symbol = '⫰ '
```
