# Swift

By default the `swift` module shows the currently installed version of [Swift](https://swift.org/).
這個模組將在下列其中一個條件滿足時顯示：

- The current directory contains a `Package.swift` file
- The current directory contains a file with the `.swift` extension

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🐦 '`                              | A format string representing the symbol of Swift                          |
| `detect_extensions` | `['swift']`                          | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['Package.swift']`                  | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold 202'`                         | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `swift` module.                                              |

### 變數

| 變數      | 範例       | 說明                     |
| ------- | -------- | ---------------------- |
| version | `v5.2.4` | The version of `swift` |
| symbol  |          | 對應 `symbol` 選項的設定值     |
| style\* |          | 對應 `style` 選項的設定值      |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[swift]
format = 'via [🏎  $version](red bold)'
```
