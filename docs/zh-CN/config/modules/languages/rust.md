# Rust

By default the `swift` module shows the currently installed version of [Swift](https://swift.org/).
此组件将在符合以下任意条件时显示：

- 描述
- 配置项

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🦀 '`                              | A format string representing the symbol of Rust            |
| `detect_extensions` | `['rs']`                             | 触发此组件的扩展名                                                  |
| `detect_files`      | `['Cargo.toml']`                     | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `style`             | `'bold red'`                         | 此组件的样式。                                                    |
| `disabled`          | `false`                              | 示例                                                         |

### 变量

| 字段        | 示例                | 描述                                           |
| --------- | ----------------- | -------------------------------------------- |
| version   | `v1.43.0-nightly` | The version of `rustc`                       |
| numver    | `1.51.0`          | The numeric component of the `rustc` version |
| toolchain | `beta`            | The toolchain version                        |
| symbol    |                   | Mirrors the value of option `symbol`         |
| style\*   |                   | Mirrors the value of option `style`          |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[rust]
format = 'via [⚙️ $version](red bold)'
```
