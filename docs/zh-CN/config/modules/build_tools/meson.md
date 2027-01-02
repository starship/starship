# Meson

The `meson` module shows the current Meson developer environment status.

The Meson project name is displayed when `$MESON_DEVENV` is set to `1` and `$MESON_PROJECT_NAME` is non-empty.

### 配置项

| 选项                  | 默认值                                | 描述                                                                                        |
| ------------------- | ---------------------------------- | ----------------------------------------------------------------------------------------- |
| `truncation_length` | `2^32 - 1`                         | Truncates a project name to `N` graphemes.                                                |
| `truncation_symbol` | `'…'`                              | The symbol used to indicate a project name was truncated. You can use `''` for no symbol. |
| `format`            | `'via [$symbol$project]($style) '` | 组件格式化模板。                                                                                  |
| `符号`                | `'⬢ '`                             | The symbol used before displaying the project name.                                       |
| `style`             | `'blue bold'`                      | 此组件的样式。                                                                                   |
| `disabled`          | `false`                            | Disables the `meson` module.                                                              |

### 变量

| 字段      | 示例         | 描述                                   |
| ------- | ---------- | ------------------------------------ |
| project | `starship` | The current Meson project name       |
| symbol  | `🐏`       | Mirrors the value of option `symbol` |
| style\* |            | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[meson]
disabled = false
truncation_symbol = '--'
symbol = ' '
style = 'bold dimmed green'
```
