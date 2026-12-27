# Maven

The `maven` module indicates the presence of a Maven project in the current directory. If the [Maven Wrapper](https://maven.apache.org/wrapper/) is enabled, the Maven version will be parsed from `.mvn/wrapper/maven-wrapper.properties` and shown.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `pom.xml` file.
- The current directory contains a `.mvn` directory.

If you use an alternate POM syntax (for example `pom.hocon`), add its filename to `detect_files`.

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🅼 '`                              | A format string representing the symbol of Maven.                   |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['pom.xml']`                        | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `['.mvn']`                           | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold bright-cyan'`                 | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                              | Disables the `maven` module.                                        |
| `recursive`         | `false`                              | Enables recursive finding for the `.mvn` directory.                 |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v3.2.0` | The version of `maven`  |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。
