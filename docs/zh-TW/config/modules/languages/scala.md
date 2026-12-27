# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### 選項

| 選項                  | 預設                                       | 說明                                                                        |
| ------------------- | ---------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                              | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `['.metals']`                            | 應觸發此模組的資料夾名稱。                                                             |
| `符號`                | `'🆂 '`                                  | 用來表示 Scala 符號的格式化字串。                                                      |
| `style`             | `'red bold'`                             | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                  | Disables the `scala` module.                                              |

### 變數

| 變數      | 範例       | 說明                     |
| ------- | -------- | ---------------------- |
| version | `2.13.5` | The version of `scala` |
| symbol  |          | 對應 `symbol` 選項的設定值     |
| style\* |          | 對應 `style` 選項的設定值      |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
