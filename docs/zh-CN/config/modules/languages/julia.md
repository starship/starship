# Julia

The `rlang` module shows the currently installed version of [R](https://www.r-project.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `Project.toml` file
- The current directory contains a `Manifest.toml` file
- The current directory contains a file with the `.jl` extension

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['jl']`                             | 触发此组件的扩展名                                                  |
| `detect_files`      | `['Project.toml', 'Manifest.toml']`  | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `符号`                | `'ஃ '`                               | A format string representing the symbol of Julia.          |
| `style`             | `'bold purple'`                      | 此组件的样式。                                                    |
| `disabled`          | `false`                              | Disables the `julia` module.                               |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v1.4.0` | The version of `julia`               |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[julia]
symbol = '∴ '
```
