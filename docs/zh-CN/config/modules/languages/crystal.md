# Crystal

The `crystal` module shows the currently installed version of [Crystal](https://crystal-lang.org/).
默认情况下，此组件将在满足以下任意条件时显示：

- 当前目录包含一个 `shard.yml` 文件
- 当前目录包含一个 `.cr` 文件

### 配置项

| 选项                  | 默认值                                  | 描述                                                         |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `符号`                | `'🔮 '`                              | The symbol used before displaying the version of crystal.  |
| `format`            | `'via [$symbol($version )]($style)'` | 组件格式化模板。                                                   |
| `version_format`    | `'v${raw}'`                          | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold red'`                         | 此组件的样式。                                                    |
| `detect_extensions` | `['cr']`                             | 触发此组件的扩展名                                                  |
| `detect_files`      | `['shard.yml']`                      | 触发此组件的文件名                                                  |
| `detect_folders`    | `[]`                                 | 触发此组件的文件夹                                                  |
| `disabled`          | `false`                              | Disables the `crystal` module.                             |

### 变量

| 字段      | 示例        | 描述                                   |
| ------- | --------- | ------------------------------------ |
| version | `v0.32.1` | The version of `crystal`             |
| symbol  |           | Mirrors the value of option `symbol` |
| style\* |           | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[crystal]
format = 'via [✨ $version](bold blue) '
```
