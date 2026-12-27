# Typst

The `typst` module shows the current installed version of Typst used in a project.

默认情况下，此组件将在满足以下任意条件时显示：

- 描述
- The current directory contains any `*.typ` file

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'t '`                               | A format string representing the symbol of Typst           |
| `style`             | `'bold #0093A7'`                     | 此组件的样式。                                                    |
| `detect_extensions` | `['typ']`                            | 触发此组件的扩展名                                                  |
| `detect_files`      | `['template.typ']`                   | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `disabled`          | `false`                              | Disables the `typst` module.                               |

### 变量

| 字段            | 示例       | 描述                                              |
| ------------- | -------- | ----------------------------------------------- |
| version       | `v0.9.0` | The version of `typst`, alias for typst_version |
| typst_version | `示例`     | The current Typst version                       |
| symbol        |          | Mirrors the value of option `symbol`            |
| style\*       |          | Mirrors the value of option `style`             |

\*: 此变量只能作为样式字符串的一部分使用
