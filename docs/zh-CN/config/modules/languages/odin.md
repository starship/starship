# Odin

The `odin` module shows the currently installed version of [Odin](https://odin-lang.org/). By default the module will be shown if the current directory contains a `.odin` file.

### 配置项

| 选项                  | 默认值                                  | 描述                                                     |
| ------------------- | ------------------------------------ | ------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                               |
| `show_commit`       | `false`                              | Shows the commit as part of the version.               |
| `符号`                | `'Ø '`                               | The symbol used before displaying the version of Odin. |
| `style`             | `'bold bright-blue'`                 | 此组件的样式。                                                |
| `disabled`          | `false`                              | Disables the `odin` module.                            |
| `detect_extensions` | `['odin']`                           | 触发此组件的扩展名                                              |
| `detect_files`      | `[]`                                 | 触发此组件的文件名                                              |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                              |

### 变量

| 字段      | 示例            | 描述                                   |
| ------- | ------------- | ------------------------------------ |
| version | `dev-2024-03` | The version of `odin`                |
| symbol  |               | Mirrors the value of option `symbol` |
| style\* |               | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[odin]
format = 'via [󰹩 ($version )]($style)'
show_commit = true
```
