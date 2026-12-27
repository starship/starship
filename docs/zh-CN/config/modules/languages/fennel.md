# Fennel

The `fennel` module shows the currently installed version of [Fennel](https://fennel-lang.org).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a file with the `.fnl` extension

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🧅 '`                              | The symbol used before displaying the version of fennel.   |
| `style`             | `'bold green'`                       | 此组件的样式。                                                    |
| `detect_extensions` | `['fnl']`                            | 触发此组件的扩展名                                                  |
| `detect_files`      | `[]`                                 | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `disabled`          | `true`                               | Disables the `fennel` module.                              |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v1.2.1` | The version of `fennel`              |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[fennel]
symbol = '⫰ '
```
