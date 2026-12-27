# Kotlin

The `ocaml` module shows the currently installed version of [OCaml](https://ocaml.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- The current directory contains a `.kt` or a `.kts` file

### 配置项

| 选项                  | 默认值                                  | 描述                                                                            |
| ------------------- | ------------------------------------ | ----------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                                      |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch`                    |
| `detect_extensions` | `['kt', 'kts']`                      | 触发此组件的扩展名                                                                     |
| `detect_files`      | `[]`                                 | 触发此组件的文件名                                                                     |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                                     |
| `符号`                | `'🅺 '`                              | A format string representing the symbol of Kotlin.                            |
| `style`             | `'bold blue'`                        | 此组件的样式。                                                                       |
| `kotlin_binary`     | `'kotlin'`                           | Configures the kotlin binary that Starship executes when getting the version. |
| `disabled`          | `false`                              | Disables the `kotlin` module.                                                 |

### 变量

| 字段      | 示例        | 描述                                   |
| ------- | --------- | ------------------------------------ |
| version | `v1.4.21` | The version of `kotlin`              |
| symbol  |           | Mirrors the value of option `symbol` |
| style\* |           | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[kotlin]
symbol = '🅺 '
```

```toml
# ~/.config/starship.toml

[kotlin]
# Uses the Kotlin Compiler binary to get the installed version
kotlin_binary = 'kotlinc'
```
