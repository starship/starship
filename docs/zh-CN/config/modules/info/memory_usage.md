# Memory Usage

`memory_usage` 组件显示当前系统内存和交换区使用情况。

默认情况下，如果系统交换区使用不为 0，则会显示交换区使用情况。

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项          | 默认值                                       | 描述                     |
| ----------- | ----------------------------------------- | ---------------------- |
| `threshold` | `75`                                      | 隐藏内存使用情况，除非它超过这个百分比。   |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | 组件格式化模板。               |
| `符号`        | `'🐏 '`                                   | 这个字段的内容会显示在当前内存使用情况之前。 |
| `style`     | `'white bold dimmed'`                     | 此组件的样式。                |
| `disabled`  | `true`                                    | 禁用 `memory_usage` 组件。  |

### 变量

| 字段           | 示例            | 描述                                                                 |
| ------------ | ------------- | ------------------------------------------------------------------ |
| ram          | `31GiB/65GiB` | The usage/total RAM of the current system memory.                  |
| ram_pct      | `48%`         | The percentage of the current system memory.                       |
| swap\*\*     | `1GiB/4GiB`   | The swap memory size of the current system swap memory file.       |
| swap_pct\*\* | `77%`         | The swap memory percentage of the current system swap memory file. |
| symbol       | `🐏`          | Mirrors the value of option `symbol`                               |
| style\*      |               | Mirrors the value of option `style`                                |

\*: This variable can only be used as a part of a style string \*\*: The SWAP file information is only displayed if detected on the current system

### 示例

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```
