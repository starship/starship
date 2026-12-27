# Java

The `java` module shows the currently installed version of [Java](https://www.oracle.com/java/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `pom.xml`, `build.gradle.kts`, `build.sbt`, `.java-version`, `deps.edn`, `project.clj`, `build.boot`, or `.sdkmanrc` file
- The current directory contains a file with the `.java`, `.class`, `.gradle`, `.jar`, `.clj`, or `.cljc` extension

### オプション

| オプション               | デフォルト                                                                                                                 | 説明                                                                  |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'`                                                                              | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                                                                                                           | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['java', 'class', 'jar', 'gradle', 'clj', 'cljc']`                                                                   | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['pom.xml', 'build.gradle.kts', 'build.sbt', '.java-version', 'deps.edn', 'project.clj', 'build.boot', '.sdkmanrc']` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                                                                                                  | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `記号`                | `'☕ '`                                                                                                                | Java の記号を表すフォーマット文字列です。                                             |
| `style`             | `'red dimmed'`                                                                                                        | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                                                                                               | Disables the `java` module.                                         |

### 変数

| 変数      | 設定例   | 説明                      |
| ------- | ----- | ----------------------- |
| version | `v14` | The version of `java`   |
| symbol  |       | オプション `symbol` の値をミラーする |
| style\* |       | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[java]
symbol = '🌟 '
```
