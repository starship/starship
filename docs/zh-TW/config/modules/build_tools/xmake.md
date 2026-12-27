# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). By default
the module will be activated if any of the following conditions are met:

- The current directory contains a `xmake.lua` file

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'△ '`                               | The symbol used before the version of xmake.                              |
| `detect_extensions` | `[]`                                 | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['xmake.lua']`                      | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold green'`                       | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `xmake` module.                                              |

### 變數

| 變數      | 範例       | 說明                 |
| ------- | -------- | ------------------ |
| version | `v2.9.5` | xmake 的版本          |
| symbol  |          | 對應 `symbol` 選項的設定值 |
| style\* |          | 對應 `style` 選項的設定值  |

\*: 此變數僅能用於 style 字串的一部分
