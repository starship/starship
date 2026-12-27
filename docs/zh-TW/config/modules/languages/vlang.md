# V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### 選項

| 選項                  | 預設                                           | 說明                                                                        |
| ------------------- | -------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`         | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                  | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'V '`                                       | 用來表示 V 符號的格式化字串。                                                          |
| `detect_extensions` | `['v']`                                      | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                         | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'blue bold'`                                | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                      | Disables the `vlang` module.                                              |

### 變數

| 變數      | 範例     | 說明                 |
| ------- | ------ | ------------------ |
| version | `v0.2` | The version of `v` |
| symbol  |        | 對應 `symbol` 選項的設定值 |
| style\* |        | 對應 `style` 選項的設定值  |

### 範例

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```
