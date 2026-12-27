# Lua

The `lua` module shows the currently installed version of [Lua](http://www.lua.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `.lua-version` file
- The current directory contains a `lua` directory
- The current directory contains a file with the `.lua` extension

### 選項

| 選項                  | 預設                                   | 說明                                                                         |
| ------------------- | ------------------------------------ | -------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                    |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch`  |
| `符號`                | `'🌙 '`                              | 用來表示 Lua 符號的格式化字串。                                                         |
| `detect_extensions` | `['lua']`                            | 應觸發此模組的副檔名。                                                                |
| `detect_files`      | `['.lua-version']`                   | 應觸發此模組的檔案名稱。                                                               |
| `detect_folders`    | `['lua']`                            | 應觸發此模組的資料夾名稱。                                                              |
| `style`             | `'bold blue'`                        | 這個模組的風格。                                                                   |
| `lua_binary`        | `'lua'`                              | Configures the lua binary that Starship executes when getting the version. |
| `disabled`          | `false`                              | Disables the `lua` module.                                                 |

### 變數

| 變數      | 範例       | 說明                   |
| ------- | -------- | -------------------- |
| version | `v5.4.0` | The version of `lua` |
| symbol  |          | 對應 `symbol` 選項的設定值   |
| style\* |          | 對應 `style` 選項的設定值    |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[lua]
format = 'via [🌕 $version](bold blue) '
```
