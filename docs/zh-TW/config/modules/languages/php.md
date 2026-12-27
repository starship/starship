# PHP

The `php` module shows the currently installed version of [PHP](https://www.php.net/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `composer.json` file
- The current directory contains a `.php-version` file
- The current directory contains a `.php` extension

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🐘 '`                              | 顯示在 PHP 版本之前的符號。                                                          |
| `detect_extensions` | `['php']`                            | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['composer.json', '.php-version']`  | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'147 bold'`                         | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `php` module.                                                |

### 變數

| 變數      | 範例       | 說明                   |
| ------- | -------- | -------------------- |
| version | `v7.3.8` | The version of `php` |
| symbol  |          | 對應 `symbol` 選項的設定值   |
| style\* |          | 對應 `style` 選項的設定值    |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[php]
format = 'via [🔹 $version](147 bold) '
```
