# Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项                  | 默认值                                                                  | 描述                                               |
| ------------------- | -------------------------------------------------------------------- | ------------------------------------------------ |
| `符号`                | `'mise '`                                                            | The symbol used before displaying _mise_ health. |
| `style`             | `'bold purple'`                                                      | 此组件的样式。                                          |
| `format`            | `'on [$symbol$health]($style) '`                                     | 组件格式化模板。                                         |
| `detect_extensions` | `[]`                                                                 | 触发此组件的扩展名                                        |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | 触发此组件的文件名                                        |
| `detect_folders`    | `['.mise']`                                                          | 触发此组件的文件夹                                        |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.    |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.  |
| `disabled`          | `true`                                                               | Disables the `mise` module.                      |

### 变量

| 字段      | 示例        | 描述                                   |
| ------- | --------- | ------------------------------------ |
| health  | `healthy` | The health of _mise_                 |
| symbol  |           | Mirrors the value of option `symbol` |
| style\* |           | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```
