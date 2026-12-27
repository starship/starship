# PureScript

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `spago.dhall` file
- The current directory contains a `spago.yaml` file
- The current directory contains a `spago.lock` file
- The current directory contains a file with the `.purs` extension

### 選項

| 選項                  | 預設                                            | 說明                                                                        |
| ------------------- | --------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`          | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                   | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'<=> '`                                      | The symbol used before displaying the version of PureScript.              |
| `detect_extensions` | `['purs']`                                    | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                          | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold white'`                                | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                       | Disables the `purescript` module.                                         |

### 變數

| 變數      | 範例       | 說明                          |
| ------- | -------- | --------------------------- |
| version | `0.13.5` | The version of `purescript` |
| symbol  |          | 對應 `symbol` 選項的設定值          |
| style\* |          | 對應 `style` 選項的設定值           |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```
