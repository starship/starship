# Kotlin

The `kotlin` module shows the currently installed version of [Kotlin](https://kotlinlang.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `.kt` or a `.kts` file

### 選項

| 選項                  | 預設                                   | 說明                                                                            |
| ------------------- | ------------------------------------ | ----------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                       |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch`     |
| `detect_extensions` | `['kt', 'kts']`                      | 應觸發此模組的副檔名。                                                                   |
| `detect_files`      | `[]`                                 | 應觸發此模組的檔案名稱。                                                                  |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                                 |
| `符號`                | `'🅺 '`                              | 用來表示 Kotlin 符號的格式化字串。                                                         |
| `style`             | `'bold blue'`                        | 這個模組的風格。                                                                      |
| `kotlin_binary`     | `'kotlin'`                           | Configures the kotlin binary that Starship executes when getting the version. |
| `disabled`          | `false`                              | Disables the `kotlin` module.                                                 |

### 變數

| 變數      | 範例        | 說明                      |
| ------- | --------- | ----------------------- |
| version | `v1.4.21` | The version of `kotlin` |
| symbol  |           | 對應 `symbol` 選項的設定值      |
| style\* |           | 對應 `style` 選項的設定值       |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[kotlin]
symbol = '🅺 '
```

```toml
# ~/.config/starship.toml

[kotlin]
# Uses the Kotlin Compiler binary to get the installed version
kotlin_binary = 'kotlinc'
```
