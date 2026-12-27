# Java

The `java` module shows the currently installed version of [Java](https://www.oracle.com/java/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `pom.xml`, `build.gradle.kts`, `build.sbt`, `.java-version`, `deps.edn`, `project.clj`, `build.boot`, or `.sdkmanrc` file
- The current directory contains a file with the `.java`, `.class`, `.gradle`, `.jar`, `.clj`, or `.cljc` extension

### 選項

| 選項                  | 預設                                                                                                                    | 說明                                                                        |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'`                                                                              | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                                                                                           | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['java', 'class', 'jar', 'gradle', 'clj', 'cljc']`                                                                   | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['pom.xml', 'build.gradle.kts', 'build.sbt', '.java-version', 'deps.edn', 'project.clj', 'build.boot', '.sdkmanrc']` | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `[]`                                                                                                                  | 應觸發此模組的資料夾名稱。                                                             |
| `符號`                | `'☕ '`                                                                                                                | 用來表示 Java 符號的格式化字串                                                        |
| `style`             | `'red dimmed'`                                                                                                        | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                                                                                               | Disables the `java` module.                                               |

### 變數

| 變數      | 範例    | 說明                    |
| ------- | ----- | --------------------- |
| version | `v14` | The version of `java` |
| symbol  |       | 對應 `symbol` 選項的設定值    |
| style\* |       | 對應 `style` 選項的設定值     |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[java]
symbol = '🌟 '
```
