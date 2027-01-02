# R

The `rlang` module shows the currently installed version of [R](https://www.r-project.org/). The module will be shown if
any of the following conditions are met:

- The current directory contains a file with the `.R` extension.
- The current directory contains a file with the `.Rd` extension.
- The current directory contains a file with the `.Rmd` extension.
- The current directory contains a file with the `.Rproj` extension.
- The current directory contains a file with the `.Rsx` extension.
- The current directory contains a `DESCRIPTION` file
- The current directory contains a `.Rproj.user` folder

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'📐 '`                              | A format string representing the symbol of R.                             |
| `style`             | `'blue bold'`                        | 這個模組的風格。                                                                  |
| `detect_extensions` | `['R', 'Rd', 'Rmd', 'Rproj', 'Rsx']` | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['DESCRIPTION']`                    | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `['.Rproj.user']`                    | 應觸發此模組的資料夾名稱。                                                             |
| `disabled`          | `false`                              | Disables the `rlang` module.                                              |

### 變數

| 變數      | 範例            | 說明                 |
| ------- | ------------- | ------------------ |
| version | `v4.0.5`      | The version of `R` |
| symbol  |               | 對應 `symbol` 選項的設定值 |
| style   | `'blue bold'` | 對應 `style` 選項的設定值  |

### 範例

```toml
# ~/.config/starship.toml

[rlang]
format = 'with [📐 $version](blue bold) '
```
