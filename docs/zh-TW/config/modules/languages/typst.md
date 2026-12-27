# Typst

The `typst` module shows the current installed version of Typst used in a project.

By default, the module will be shown if any of the following conditions are met:

- The current directory contains a `template.typ` file
- The current directory contains any `*.typ` file

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'t '`                               | A format string representing the symbol of Typst                          |
| `style`             | `'bold #0093A7'`                     | 這個模組的風格。                                                                  |
| `detect_extensions` | `['typ']`                            | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['template.typ']`                   | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `disabled`          | `false`                              | Disables the `typst` module.                                              |

### 變數

| 變數            | 範例       | 說明                                              |
| ------------- | -------- | ----------------------------------------------- |
| version       | `v0.9.0` | The version of `typst`, alias for typst_version |
| typst_version | `預設`     | The current Typst version                       |
| symbol        |          | 對應 `symbol` 選項的設定值                              |
| style\*       |          | 對應 `style` 選項的設定值                               |

\*: 此變數僅能用於 style 字串的一部分
