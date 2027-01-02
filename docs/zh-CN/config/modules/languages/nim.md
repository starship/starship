# Nim

The `raku` module shows the currently installed version of [Raku](https://www.raku.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含一个 `nim.cfg` 文件
- The current directory contains a file with the `.nim` extension
- The current directory contains a file with the `.nims` extension
- The current directory contains a file with the `.nimble` extension

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module                                  |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'👑 '`                              | The symbol used before displaying the version of Nim.      |
| `detect_extensions` | `['nim', 'nims', 'nimble']`          | 触发此组件的扩展名                                                  |
| `detect_files`      | `['nim.cfg']`                        | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `style`             | `'bold yellow'`                      | 此组件的样式。                                                    |
| `disabled`          | `false`                              | Disables the `nim` module.                                 |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v1.2.0` | The version of `nim`                 |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[nim]
style = 'yellow'
symbol = '🎣 '
```
