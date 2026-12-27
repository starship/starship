# Elm

The `elm` module shows the currently installed version of [Elm](https://elm-lang.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `elm.json` file
- The current directory contains a `elm-package.json` file
- The current directory contains a `.elm-version` file
- The current directory contains a `elm-stuff` folder
- The current directory contains `*.elm` files

### 選項

| 選項                  | 預設                                                 | 說明                                                                        |
| ------------------- | -------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`               | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                        | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🌳 '`                                            | A format string representing the symbol of Elm.                           |
| `detect_extensions` | `['elm']`                                          | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['elm.json', 'elm-package.json', '.elm-version']` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `['elm-stuff']`                                    | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'cyan bold'`                                      | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                            | Disables the `elm` module.                                                |

### 變數

| 變數      | 範例        | 說明                   |
| ------- | --------- | -------------------- |
| version | `v0.19.1` | The version of `elm` |
| symbol  |           | 對應 `symbol` 選項的設定值   |
| style\* |           | 對應 `style` 選項的設定值    |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[elm]
format = 'via [ $version](cyan bold) '
```
