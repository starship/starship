# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/)
The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### 選項

| 選項                  | 預設                                  | 說明                                                                        |
| ------------------- | ----------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'S '`                              | 用來表示 Solidity 符號的格式化字串。                                                   |
| `compiler`          | `['solc']`                          | Solidity 的預設編譯器。                                                          |
| `detect_extensions` | `['sol']`                           | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `[]`                                | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold blue'`                       | 這個模組的風格。                                                                  |
| `disabled`          | `false`                             | 停用此模組。                                                                    |

### 變數

| 變數      | 範例       | 說明                        |
| ------- | -------- | ------------------------- |
| version | `v0.8.1` | The version of `solidity` |
| symbol  |          | 對應 `symbol` 選項的設定值        |
| style\* |          | 對應 `style` 選項的設定值         |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
