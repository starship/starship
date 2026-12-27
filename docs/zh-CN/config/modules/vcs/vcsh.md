# VCSH

The `vcsh` module displays the current active [VCSH](https://github.com/RichiH/vcsh) repository.
The module will be shown only if a repository is currently in use.

### 配置项

| 选项         | 默认值                              | 描述                                                     |
| ---------- | -------------------------------- | ------------------------------------------------------ |
| `符号`       | `''`                             | The symbol used before displaying the repository name. |
| `style`    | `'bold yellow'`                  | 此组件的样式。                                                |
| `format`   | `'vcsh [$symbol$repo]($style) '` | 组件格式化模板。                                               |
| `disabled` | `false`                          | Disables the `vcsh` module.                            |

### 变量

| 字段      | 示例                                          | 描述                                   |
| ------- | ------------------------------------------- | ------------------------------------ |
| repo    | `dotfiles` if in a VCSH repo named dotfiles | The active repository name           |
| symbol  |                                             | Mirrors the value of option `symbol` |
| style\* | `black bold dimmed`                         | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[vcsh]
format = '[🆅 $repo](bold blue) '
```
