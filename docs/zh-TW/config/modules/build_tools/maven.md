# Maven

The `maven` module indicates the presence of a Maven project in the current directory. If the [Maven Wrapper](https://maven.apache.org/wrapper/) is enabled, the Maven version will be parsed from `.mvn/wrapper/maven-wrapper.properties` and shown.

By default the module will be shown if any of the following conditions are met:

- The current directory contains a `pom.xml` file.
- The current directory contains a `.mvn` directory.

If you use an alternate POM syntax (for example `pom.hocon`), add its filename to `detect_files`.

### 選項

| 選項                  | 預設                                   | 說明                                                                        |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'🅼 '`                              | A format string representing the symbol of Maven.                         |
| `detect_extensions` | `[]`                                 | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `['pom.xml']`                        | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `['.mvn']`                           | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold bright-cyan'`                 | 這個模組的風格。                                                                  |
| `disabled`          | `false`                              | Disables the `maven` module.                                              |
| `recursive`         | `false`                              | Enables recursive finding for the `.mvn` directory.                       |

### 變數

| 變數      | 範例       | 說明                     |
| ------- | -------- | ---------------------- |
| version | `v3.2.0` | The version of `maven` |
| symbol  |          | 對應 `symbol` 選項的設定值     |
| style\* |          | 對應 `style` 選項的設定值      |

\*: 此變數僅能用於 style 字串的一部分
