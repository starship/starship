# Gradle

The `gradle` module shows the version of the [Gradle Wrapper](https://docs.gradle.org/current/userguide/gradle_wrapper.html) currently used in the project directory.

默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `gradle/wrapper/gradle-wrapper.properties` directory.
- The current directory contains a file ending with `.gradle` or `.gradle.kts`.

The `gradle` module is only able to read your Gradle Wrapper version from your config file, we don't execute your wrapper, because of the security concerns.

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🅶 '`                              | A format string representing the symbol of Gradle.         |
| `detect_extensions` | `['gradle', 'gradle.kts']`           | 触发此组件的扩展名                                                  |
| `detect_files`      | `[]`                                 | 触发此组件的文件名                                                  |
| `detect_folders`    | `['gradle']`                         | 触发此组件的文件夹                                                  |
| `style`             | `'bold bright-cyan'`                 | 此组件的样式。                                                    |
| `disabled`          | `false`                              | Disables the `gradle` module.                              |
| `recursive`         | `false`                              | Enables recursive finding for the `gradle` directory.      |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v7.5.1` | The version of `gradle`              |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用
