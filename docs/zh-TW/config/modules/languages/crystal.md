# Crystal

The `crystal` module shows the currently installed version of [Crystal](https://crystal-lang.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `shard.yml` file
- The current directory contains a `.cr` file

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `符號`                | `'🔮 '`                              | 顯示在 Crystal 版本之前的符號。                                                      |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold red'`                         | 這個模組的風格。                                                                  |
| `detect_extensions` | `['cr']`                             | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['shard.yml']`                      | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `disabled`          | `false`                              | Disables the `crystal` module.                                            |

### 變數

| 變數      | 範例        | 說明                       |
| ------- | --------- | ------------------------ |
| version | `v0.32.1` | The version of `crystal` |
| symbol  |           | 對應 `symbol` 選項的設定值       |
| style\* |           | 對應 `style` 選項的設定值        |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[crystal]
format = 'via [✨ $version](bold blue) '
```
