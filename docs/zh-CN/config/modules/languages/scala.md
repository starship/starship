# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### 配置项

| 选项                  | 默认值                                      | 描述                                                         |
| ------------------- | ---------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                              | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | 触发此组件的扩展名                                                  |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | 触发此组件的文件名                                                  |
| `detect_folders`    | `['.metals']`                            | 触发此组件的文件夹                                                  |
| `符号`                | `'🆂 '`                                  | A format string representing the symbol of Scala.          |
| `style`             | `'red bold'`                             | 此组件的样式。                                                    |
| `disabled`          | `false`                                  | Disables the `scala` module.                               |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `2.13.5` | The version of `scala`               |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
