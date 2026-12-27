# Quarto

The `quarto` module shows the current installed version of Quarto used in a project.

By default, the module will be shown if any of the following conditions are met:

- The current directory contains a `_quarto.yml` file
- The current directory contains any `*.qmd` file

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'⨁ '`                               | A format string representing the symbol of Quarto                         |
| `style`             | `'bold #75AADB'`                     | 這個模組的風格。                                                                  |
| `detect_extensions` | `['qmd']`                            | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['_quarto.yml']`                    | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `disabled`          | `false`                              | Disables the `quarto` module.                                             |

### 變數

| 變數      | 範例        | 說明                      |
| ------- | --------- | ----------------------- |
| version | `1.4.549` | The version of `quarto` |
| symbol  |           | 對應 `symbol` 選項的設定值      |
| style\* |           | 對應 `style` 選項的設定值       |

\*: 此變數僅能用於 style 字串的一部分
