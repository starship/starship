# Quarto

The `quarto` module shows the current installed version of Quarto used in a project.

默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `_quarto.yml` file
- The current directory contains any `*.qmd` file

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'⨁ '`                               | A format string representing the symbol of Quarto          |
| `style`             | `'bold #75AADB'`                     | 此组件的样式。                                                    |
| `detect_extensions` | `['qmd']`                            | 触发此组件的扩展名                                                  |
| `detect_files`      | `['_quarto.yml']`                    | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `disabled`          | `false`                              | Disables the `quarto` module.                              |

### 变量

| 字段      | 示例        | 描述                                   |
| ------- | --------- | ------------------------------------ |
| version | `1.4.549` | The version of `quarto`              |
| symbol  |           | Mirrors the value of option `symbol` |
| style\* |           | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用
