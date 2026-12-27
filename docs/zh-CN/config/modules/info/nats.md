# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### 配置项

| 选项         | 默认值                           | 描述                                                           |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `符号`       | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | 此组件的样式。                                                      |
| `format`   | `'[$symbol($name )]($style)'` | 组件格式化模板。                                                     |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### 变量

| 字段      | 示例          | 描述                                   |
| ------- | ----------- | ------------------------------------ |
| name    | `localhost` | The name of the NATS context         |
| symbol  |             | Mirrors the value of option `symbol` |
| style\* |             | Mirrors the value of option `style`  |

### 示例

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
