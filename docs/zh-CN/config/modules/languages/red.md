# Red

By default the `red` module shows the currently installed version of [Red](https://www.red-lang.org/).
此组件将在符合以下任意条件时显示：

- The current directory contains a file with `.red` or `.reds` extension

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🔺 '`                              | A format string representing the symbol of Red.            |
| `detect_extensions` | `['red', 'reds']`                    | 触发此组件的扩展名                                                  |
| `detect_files`      | `[]`                                 | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `style`             | `'red bold'`                         | 此组件的样式。                                                    |
| `disabled`          | `false`                              | Disables the `red` module.                                 |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v2.5.1` | The version of `red`                 |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[red]
symbol = '🔴 '
```
