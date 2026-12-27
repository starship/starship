# PureScript

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含一个 `spago.dhall` 文件
- 当前目录包含一个 `spago.yaml` 文件
- 当前目录包含一个 `spago.lock` 文件
- The current directory contains a file with the `.purs` extension

### 配置项

| 选项                  | 默认值                                           | 描述                                                           |
| ------------------- | --------------------------------------------- | ------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`          | 组件格式化模板。                                                     |
| `version_format`    | `'v${raw}'`                                   | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch`   |
| `符号`                | `'<=> '`                                      | The symbol used before displaying the version of PureScript. |
| `detect_extensions` | `['purs']`                                    | 触发此组件的扩展名                                                    |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | 触发此组件的文件名                                                    |
| `detect_folders`    | `[]`                                          | 触发此组件的文件夹                                                    |
| `style`             | `'bold white'`                                | 此组件的样式。                                                      |
| `disabled`          | `false`                                       | Disables the `purescript` module.                            |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `0.13.5` | The version of `purescript`          |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```
