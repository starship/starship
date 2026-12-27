# Helm

The `helm` module shows the currently installed version of [Helm](https://helm.sh/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `helmfile.yaml` file
- The current directory contains a `Chart.yaml` file

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `[]`                                 | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['helmfile.yaml', 'Chart.yaml']`    | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `符號`                | `'⎈ '`                               | 用來表示 Helm 符號的格式化字串。                                                       |
| `style`             | `'bold white'`                       | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `helm` module.                                               |

### 變數

| 變數      | 範例       | 說明                    |
| ------- | -------- | --------------------- |
| version | `v3.1.1` | The version of `helm` |
| symbol  |          | 對應 `symbol` 選項的設定值    |
| style\* |          | 對應 `style` 選項的設定值     |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[helm]
format = 'via [⎈ $version](bold white) '
```
