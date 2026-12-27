# Gleam

The `gleam` module shows the currently installed version of [Gleam](https://gleam.run/).
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含 `gleam.toml` 文件
- The current directory contains a file with the `.gleam` extension

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'⭐ '`                               | A format string representing the symbol of Gleam.          |
| `detect_extensions` | `['gleam']`                          | 触发此组件的扩展名                                                  |
| `detect_files`      | `['gleam.toml']`                     | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `style`             | `'bold #FFAFF3'`                     | 此组件的样式。                                                    |
| `disabled`          | `false`                              | Disables the `gleam` module.                               |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v1.0.0` | The version of `gleam`               |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[gleam]
format = 'via [⭐ $version](bold red) '
```
