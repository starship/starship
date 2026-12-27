# Java

The `julia` module shows the currently installed version of [Julia](https://julialang.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `pom.xml`, `build.gradle.kts`, `build.sbt`, `.java-version`, `deps.edn`, `project.clj`, `build.boot`, or `.sdkmanrc` file
- The current directory contains a file with the `.java`, `.class`, `.gradle`, `.jar`, `.clj`, or `.cljc` extension

### 配置项

| 选项                  | 默认值                                                                                                                   | 描述                                                         |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'`                                                                              | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                                                                                                           | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['java', 'class', 'jar', 'gradle', 'clj', 'cljc']`                                                                   | 触发此组件的扩展名                                                  |
| `detect_files`      | `['pom.xml', 'build.gradle.kts', 'build.sbt', '.java-version', 'deps.edn', 'project.clj', 'build.boot', '.sdkmanrc']` | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                                                                                                  | 触发此组件的文件夹                                                  |
| `符号`                | `'☕ '`                                                                                                                | A format string representing the symbol of Java            |
| `style`             | `'red dimmed'`                                                                                                        | 此组件的样式。                                                    |
| `disabled`          | `false`                                                                                                               | 禁用 `java` 组件。                                              |

### 变量

| 字段      | 示例    | 描述                                   |
| ------- | ----- | ------------------------------------ |
| version | `v14` | The version of `java`                |
| symbol  |       | Mirrors the value of option `symbol` |
| style\* |       | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[java]
symbol = '🌟 '
```
