# Guix-shell

The `guix_shell` module shows the [guix-shell](https://guix.gnu.org/manual/devel/en/html_node/Invoking-guix-shell.html) environment.
The module will be shown when inside a guix-shell environment.

### 配置项

| 选项         | 默认值                        | 描述                                                     |
| ---------- | -------------------------- | ------------------------------------------------------ |
| `format`   | `'via [$symbol]($style) '` | 组件格式化模板。                                               |
| `符号`       | `'🐃 '`                    | A format string representing the symbol of guix-shell. |
| `style`    | `'yellow bold'`            | 此组件的样式。                                                |
| `disabled` | `false`                    | Disables the `guix_shell` module.                      |

### 变量

| 字段      | 示例 | 描述                                   |
| ------- | -- | ------------------------------------ |
| symbol  |    | Mirrors the value of option `symbol` |
| style\* |    | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[guix_shell]
disabled = true
format = 'via [🐂](yellow bold) '
```
