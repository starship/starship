# Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### 配置项

| 选项         | 默认值                             | 描述                                                                |
| ---------- | ------------------------------- | ----------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | 组件格式化模板。                                                          |
| `符号`       | `'🛜 '`                         | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`            | 此组件的样式。                                                           |
| `disabled` | `false`                         | Disables the `netns` module.                                      |

### 变量

| 字段      | 示例         | 描述                                        |
| ------- | ---------- | ----------------------------------------- |
| name    | `my-netns` | The name of the current network namespace |
| symbol  |            | Mirrors the value of option `symbol`      |
| style\* |            | Mirrors the value of option `style`       |

### 示例

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```
