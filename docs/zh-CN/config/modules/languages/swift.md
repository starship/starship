# Swift

By default the `swift` module shows the currently installed version of [Swift](https://swift.org/).
此组件将在符合以下任意条件时显示：

- The current directory contains a `Package.swift` file
- The current directory contains a file with the `.swift` extension

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🐦 '`                              | A format string representing the symbol of Swift           |
| `detect_extensions` | `['swift']`                          | 触发此组件的扩展名                                                  |
| `detect_files`      | `['Package.swift']`                  | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `style`             | `'bold 202'`                         | 此组件的样式。                                                    |
| `disabled`          | `false`                              | Disables the `swift` module.                               |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v5.2.4` | The version of `swift`               |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[swift]
format = 'via [🏎  $version](red bold)'
```
