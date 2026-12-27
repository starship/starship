# CMake

The `cmake` module shows the currently installed version of [CMake](https://cmake.org/). By default
the module will be activated if any of the following conditions are met:

- The current directory contains a `CMakeLists.txt` file
- The current directory contains a `CMakeCache.txt` file

### 選項

| 選項                  | 預設                                     | 說明                                                                        |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`   | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                            | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'△ '`                                 | 顯示在 Cmake 版本之前的符號。                                                        |
| `detect_extensions` | `[]`                                   | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                   | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold blue'`                          | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                | Disables the `cmake` module.                                              |

### 變數

| 變數      | 範例        | 說明                 |
| ------- | --------- | ------------------ |
| version | `v3.17.3` | cmake 的版本          |
| symbol  |           | 對應 `symbol` 選項的設定值 |
| style\* |           | 對應 `style` 選項的設定值  |

\*: 此變數僅能用於 style 字串的一部分
