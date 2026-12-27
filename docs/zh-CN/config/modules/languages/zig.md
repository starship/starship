# Zig

By default the `zig` module shows the currently installed version of [Zig](https://ziglang.org/).
此组件将在符合以下任意条件时显示：

- The current directory contains a `.zig` file

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'↯ '`                               | The symbol used before displaying the version of Zig.      |
| `style`             | `'bold yellow'`                      | 此组件的样式。                                                    |
| `disabled`          | `false`                              | Disables the `zig` module.                                 |
| `detect_extensions` | `['zig']`                            | 触发此组件的扩展名                                                  |
| `detect_files`      | `[]`                                 | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v0.6.0` | The version of `zig`                 |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[zig]
symbol = '⚡️ '
```
