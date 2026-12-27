# Gradle

The `gradle` module shows the version of the [Gradle Wrapper](https://docs.gradle.org/current/userguide/gradle_wrapper.html)
currently used in the project directory.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `gradle/wrapper/gradle-wrapper.properties` directory.
- The current directory contains a file ending with `.gradle` or `.gradle.kts`.

The `gradle` module is only able to read your Gradle Wrapper version from your config file, we don't execute your wrapper, because of the security concerns.

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🅶 '`                              | Gradle のシンボルを表すフォーマット文字列                                            |
| `detect_extensions` | `['gradle', 'gradle.kts']`           | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `['gradle']`                         | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold bright-cyan'`                 | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                              | Disables the `gradle` module.                                       |
| `recursive`         | `false`                              | Enables recursive finding for the `gradle` directory.               |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v7.5.1` | The version of `gradle` |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。
