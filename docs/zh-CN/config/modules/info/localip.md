# Local IP

The `localip` module shows the IPv4 address of the primary network interface.

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项         | 默认值                       | 描述                                                     |
| ---------- | ------------------------- | ------------------------------------------------------ |
| `ssh_only` | `true`                    | Only show IP address when connected to an SSH session. |
| `format`   | `'[$localipv4]($style) '` | 组件格式化模板。                                               |
| `style`    | `'bold yellow'`           | 此组件的样式。                                                |
| `disabled` | `true`                    | Disables the `localip` module.                         |

### 变量

| 字段        | 示例           | 描述                                  |
| --------- | ------------ | ----------------------------------- |
| localipv4 | 192.168.1.13 | Contains the primary IPv4 address   |
| style\*   |              | Mirrors the value of option `style` |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship/config.toml

[localip]
ssh_only = false
format = '@[$localipv4](bold red) '
disabled = false
```
