# COBOL / GNUCOBOL

The `kotlin` module shows the currently installed version of [Kotlin](https://kotlinlang.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains any files ending in `.cob` or `.COB`
- The current directory contains any files ending in `.cbl` or `.CBL`

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `符号`                | `'⚙️ '`                              | The symbol used before displaying the version of COBOL.    |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold blue'`                        | 此组件的样式。                                                    |
| `detect_extensions` | `['cbl', 'cob', 'CBL', 'COB']`       | 触发此组件的扩展名                                                  |
| `detect_files`      | `[]`                                 | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `disabled`          | `false`                              | Disables the `cobol` module.                               |

### 变量

| 字段      | 示例         | 描述                                   |
| ------- | ---------- | ------------------------------------ |
| version | `v3.1.2.0` | `cobol` 版本                           |
| symbol  |            | Mirrors the value of option `symbol` |
| style\* |            | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用
