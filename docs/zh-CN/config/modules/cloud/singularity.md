# Singularity

选项

### 配置项

| 选项         | 默认值                            | 描述                                               |
| ---------- | ------------------------------ | ------------------------------------------------ |
| `format`   | `'[$symbol\[$env\]]($style) '` | 组件格式化模板。                                         |
| `符号`       | `''`                           | A format string displayed before the image name. |
| `style`    | `'bold dimmed blue'`           | 此组件的样式。                                          |
| `disabled` | `false`                        | Disables the `singularity` module.               |

### 变量

| 字段      | 示例           | 描述                                   |
| ------- | ------------ | ------------------------------------ |
| env     | `centos.img` | The current Singularity image        |
| symbol  |              | Mirrors the value of option `symbol` |
| style\* |              | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```
