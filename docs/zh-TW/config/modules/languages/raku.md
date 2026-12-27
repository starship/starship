# Raku

The `raku` module shows the currently installed version of [Raku](https://www.raku.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `META6.json` file
- The current directory contains a `.p6`, `.pm6`, `.raku`, `.rakumod` or `.pod6`

### 選項

| 選項                  | 預設                                               | 說明                                                                        |
| ------------------- | ------------------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version-$vm_version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'${raw}'`                                       | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🦋 '`                                          | The symbol used before displaying the version of Raku                     |
| `detect_extensions` | `['p6', 'pm6', 'pod6', 'raku', 'rakumod']`       | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['META6.json']`                                 | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                             | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold 149'`                                     | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                          | Disables the `raku` module.                                               |

### 變數

| 變數         | 範例     | 說明                                   |
| ---------- | ------ | ------------------------------------ |
| version    | `v6.d` | The version of `raku`                |
| vm_version | `moar` | The version of VM `raku` is built on |
| symbol     |        | 對應 `symbol` 選項的設定值                   |
| style\*    |        | 對應 `style` 選項的設定值                    |

### 範例

```toml
# ~/.config/starship.toml

[raku]
format = 'via [🦪 $version]($style) '
```
