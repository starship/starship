# SHLVL

启用 12 小时格式

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项              | 默认值                          | 描述                                                                  |
| --------------- | ---------------------------- | ------------------------------------------------------------------- |
| `threshold`     | `2`                          | Display threshold.                                                  |
| `format`        | `'[$symbol$shlvl]($style) '` | 组件格式化模板。                                                            |
| `符号`            | `'↕️  '`                     | The symbol used to represent the `SHLVL`.                           |
| `repeat`        | `false`                      | Causes `symbol` to be repeated by the current `SHLVL` amount.       |
| `repeat_offset` | `0`                          | Decrements number of times `symbol` is repeated by the offset value |
| `style`         | `'bold yellow'`              | 此组件的样式。                                                             |
| `disabled`      | `true`                       | Disables the `shlvl` module.                                        |

### 变量

| 字段      | 示例  | 描述                                   |
| ------- | --- | ------------------------------------ |
| shlvl   | `3` | The current value of `SHLVL`         |
| symbol  |     | Mirrors the value of option `symbol` |
| style\* |     | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[shlvl]
disabled = false
format = '$shlvl level(s) down'
threshold = 3
```

触发此组件的文件夹

```toml
# ~/.config/starship.toml

[shlvl]
disabled = false
format = '[$symbol]($style)'
repeat = true
symbol = '❯'
repeat_offset = 1
```
