# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). 默认情况下，此组件将在满足以下任意条件时启用：

- 描述

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'△ '`                               | The symbol used before the version of xmake.               |
| `detect_extensions` | `[]`                                 | Which extensions should trigger this module                |
| `detect_files`      | `['xmake.lua']`                      | Which filenames should trigger this module                 |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module                   |
| `style`             | `'bold green'`                       | 此组件的样式。                                                    |
| `disabled`          | `false`                              | Disables the `xmake` module.                               |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v2.9.5` | The version of xmake                 |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用
