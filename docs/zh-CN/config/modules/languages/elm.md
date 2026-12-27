# Elm

The `elm` module shows the currently installed version of [Elm](https://elm-lang.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含一个 `elm.json` 文件
- 当前目录包含一个 `elm-package.json` 文件
- The current directory contains a `.elm-version` file
- The current directory contains a `elm-stuff` folder
- The current directory contains `*.elm` files

### 配置项

| 选项                  | 默认值                                                | 描述                                                         |
| ------------------- | -------------------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`               | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                                        | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'🌳 '`                                            | A format string representing the symbol of Elm.            |
| `detect_extensions` | `['elm']`                                          | 触发此组件的扩展名                                                  |
| `detect_files`      | `['elm.json', 'elm-package.json', '.elm-version']` | 触发此组件的文件名                                                  |
| `detect_folders`    | `['elm-stuff']`                                    | 触发此组件的文件夹                                                  |
| `style`             | `'cyan bold'`                                      | 此组件的样式。                                                    |
| `disabled`          | `false`                                            | Disables the `elm` module.                                 |

### 变量

| 字段      | 示例        | 描述                                   |
| ------- | --------- | ------------------------------------ |
| version | `v0.19.1` | The version of `elm`                 |
| symbol  |           | Mirrors the value of option `symbol` |
| style\* |           | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[elm]
format = 'via [ $version](cyan bold) '
```
