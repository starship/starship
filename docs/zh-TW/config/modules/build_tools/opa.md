# Open Policy Agent

The `opa` module shows the currently installed version of the OPA tool.
By default the module will be shown if the current directory contains a `.rego` file.

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🪖 '`                              | 用來表示 OPA 符號的格式化字串。                                                        |
| `detect_extensions` | `['rego']`                           | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `[]`                                 | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold blue'`                        | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `opa` module.                                                |

### 變數

| 變數      | 範例        | 說明                   |
| ------- | --------- | -------------------- |
| version | `v0.44.0` | The version of `opa` |
| symbol  |           | 對應 `symbol` 選項的設定值   |
| style\* |           | 對應 `style` 選項的設定值    |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[opa]
format = 'via [⛑️  $version](bold red) '
```
