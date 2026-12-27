# Container

The `container` module displays a symbol and container name, if inside a container.

### 配置项

| 选项         | 默认值                              | 描述                                        |
| ---------- | -------------------------------- | ----------------------------------------- |
| `符号`       | `'⬢'`                            | The symbol shown, when inside a container |
| `style`    | `'bold red dimmed'`              | 此组件的样式。                                   |
| `format`   | `'[$symbol \[$name\]]($style) '` | 组件格式化模板。                                  |
| `disabled` | `false`                          | Disables the `container` module.          |

### 变量

| 字段      | 示例                  | 描述                                   |
| ------- | ------------------- | ------------------------------------ |
| name    | `fedora-toolbox:35` | The name of the container            |
| symbol  |                     | Mirrors the value of option `symbol` |
| style\* |                     | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
