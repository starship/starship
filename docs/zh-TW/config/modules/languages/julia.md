# Julia

The `julia` module shows the currently installed version of [Julia](https://julialang.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `Project.toml` file
- The current directory contains a `Manifest.toml` file
- The current directory contains a file with the `.jl` extension

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['jl']`                             | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['Project.toml', 'Manifest.toml']`  | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `符號`                | `'ஃ '`                               | 用來表示 Julia 符號的格式化字串。                                                      |
| `style`             | `'bold purple'`                      | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `julia` module.                                              |

### 變數

| 變數      | 範例       | 說明                     |
| ------- | -------- | ---------------------- |
| version | `v1.4.0` | The version of `julia` |
| symbol  |          | 對應 `symbol` 選項的設定值     |
| style\* |          | 對應 `style` 選項的設定值      |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[julia]
symbol = '∴ '
```
