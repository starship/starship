# Bun

The `bun` module shows the currently installed version of the [bun](https://bun.sh) JavaScript runtime.
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `bun.lock` file
- The current directory contains a `bun.lockb` file
- The current directory contains a `bunfig.toml` file

### 選項

| 選項                  | 預設                                         | 說明                                                                        |
| ------------------- | ------------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`       | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🥟 '`                                    | 用來表示 Bun 符號的格式化字串                                                         |
| `detect_extensions` | `[]`                                       | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                       | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold red'`                               | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                    | Disables the `bun` module.                                                |

### 變數

| 變數      | 範例       | 說明                   |
| ------- | -------- | -------------------- |
| version | `v0.1.4` | The version of `bun` |
| symbol  |          | 對應 `symbol` 選項的設定值   |
| style\* |          | 對應 `style` 選項的設定值    |

\*: 此變數僅能用於 style 字串的一部分

### 範例

#### 自定義格式

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```
