# Erlang

The `erlang` module shows the currently installed version of [Erlang/OTP](https://erlang.org/doc/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `rebar.config` file.
- The current directory contains a `erlang.mk` file.

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `' '`                               | 顯示在 Erlang 版本之前的符號。                                                       |
| `style`             | `'bold red'`                         | 這個模組的風格。                                                                  |
| `detect_extensions` | `[]`                                 | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['rebar.config', 'erlang.mk']`      | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `disabled`          | `false`                              | Disables the `erlang` module.                                             |

### 變數

| 變數      | 範例        | 說明                      |
| ------- | --------- | ----------------------- |
| version | `v22.1.3` | The version of `erlang` |
| symbol  |           | 對應 `symbol` 選項的設定值      |
| style\* |           | 對應 `style` 選項的設定值       |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[erlang]
format = 'via [e $version](bold red) '
```
