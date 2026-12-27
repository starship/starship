# Maven

The `maven` module indicates the presence of a Maven project in the current directory. If the [Maven Wrapper](https://maven.apache.org/wrapper/) is enabled, the Maven version will be parsed from `.mvn/wrapper/maven-wrapper.properties` and shown.

默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含 `pom.xml` 文件.
- The current directory contains a `.mvn` directory.

If you use an alternate POM syntax (for example `pom.hocon`), add its filename to `detect_files`.

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🅼 '`                              | A format string representing the symbol of Maven.          |
| `detect_extensions` | `[]`                                 | 触发此组件的扩展名                                                  |
| `detect_files`      | `['pom.xml']`                        | 触发此组件的文件名                                                  |
| `detect_folders`    | `['.mvn']`                           | 触发此组件的文件夹                                                  |
| `style`             | `'bold bright-cyan'`                 | 此组件的样式。                                                    |
| `disabled`          | `false`                              | Disables the `maven` module.                               |
| `recursive`         | `false`                              | Enables recursive finding for the `.mvn` directory.        |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v3.2.0` | The version of `maven`               |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用
