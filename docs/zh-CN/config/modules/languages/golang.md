# Go

The `golang` module shows the currently installed version of [Go](https://golang.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含 `go.mod` 文件
- 当前目录包含 `go.sum` 文件
- 当前目录包含 `go.work` 文件
- 当前目录包含 `glide.yaml` 文件
- 当前目录包含 `Gopkg.yml` 文件
- 当前目录包含 `Gopkg.lock` 文件
- 当前目录包含 `.go-version` 文件
- 当前目录包含 `Godeps` 目录
- 当前目录包含使用 `.go` 扩展名的文件

### 配置项

| 选项                  | 默认值                                                                                       | 描述                                                                                                         |
| ------------------- | ----------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                      | 组件格式化模板。                                                                                                   |
| `version_format`    | `'v${raw}'`                                                                               | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch`                                                 |
| `符号`                | `'🐹 '`                                                                                   | A format string representing the symbol of Go.                                                             |
| `detect_extensions` | `['go']`                                                                                  | 触发此组件的扩展名                                                                                                  |
| `detect_files`      | `['go.mod', 'go.sum', 'go.work', 'glide.yaml', 'Gopkg.yml', 'Gopkg.lock', '.go-version']` | 触发此组件的文件名                                                                                                  |
| `detect_folders`    | `['Godeps']`                                                                              | 触发此组件的文件夹                                                                                                  |
| `style`             | `'bold cyan'`                                                                             | 此组件的样式。                                                                                                    |
| `not_capable_style` | `'bold red'`                                                                              | The style for the module when the go directive in the go.mod file does not match the installed Go version. |
| `disabled`          | `false`                                                                                   | 禁用 `golang` 组件。                                                                                            |

### 变量

| 字段          | 示例        | 描述                                                                                                                                          |
| ----------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| version     | `v1.12.1` | The version of `go`                                                                                                                         |
| mod_version | `1.16`    | `go` version requirement as set in the go directive of `go.mod`. Will only show if the version requirement does not match the `go` version. |
| symbol      |           | Mirrors the value of option `symbol`                                                                                                        |
| style\*     |           | Mirrors the value of option `style`                                                                                                         |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[golang]
format = 'via [🏎💨 $version](bold cyan) '
```

### Using `mod_version`

```toml
# ~/.config/starship.toml

[golang]
format = 'via [$symbol($version )($mod_version )]($style)'
```
