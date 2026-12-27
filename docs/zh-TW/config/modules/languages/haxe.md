# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### 選項

| 選項                  | 預設                                             | 說明                                                                        |
| ------------------- | ---------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`           | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                    | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | 應觸發此模組的資料夾名稱。                                                             |
| `符號`                | `'⌘ '`                                         | 用來表示 Haxe 符號的格式化字串。                                                       |
| `style`             | `'bold fg:202'`                                | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                               |

### 變數

| 變數      | 範例       | 說明                    |
| ------- | -------- | --------------------- |
| version | `v4.2.5` | The version of `haxe` |
| symbol  |          | 對應 `symbol` 選項的設定值    |
| style\* |          | 對應 `style` 選項的設定值     |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
