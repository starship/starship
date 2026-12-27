# Daml

The `daml` module shows the currently used [Daml](https://www.digitalasset.com/developers) SDK version when you are in the root directory of your Daml project. The `sdk-version` in the `daml.yaml` file will be used, unless it's overridden by the `DAML_SDK_VERSION` environment variable.
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含一个 `daml.yaml` 文件

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'Λ '`                               | A format string representing the symbol of Daml            |
| `style`             | `'bold cyan'`                        | 此组件的样式。                                                    |
| `detect_extensions` | `[]`                                 | 触发此组件的扩展名                                                  |
| `detect_files`      | `['daml.yaml']`                      | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `disabled`          | `false`                              | Disables the `daml` module.                                |

### 变量

| 字段      | 示例       | 描述                                   |
| ------- | -------- | ------------------------------------ |
| version | `v2.2.0` | The version of `daml`                |
| symbol  |          | Mirrors the value of option `symbol` |
| style\* |          | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[daml]
format = 'via [D $version](bold bright-green) '
```
