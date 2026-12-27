# Hostname

`hostname` 组件显示系统主机名。

### 配置项

| 选项                | 默认值                                    | 描述                                                                                                                         |
| ----------------- | -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `ssh_only`        | `true`                                 | 仅在连接到 SSH 会话时显示主机名。                                                                                                        |
| `ssh_symbol`      | `'🌐 '`                                | A format string representing the symbol when connected to SSH session.                                                     |
| `trim_at`         | `'.'`                                  | 当主机名过长被截断时，会截断成第一次匹配该字符串之前的主机名。 `'.'` will stop after the first dot. `''` will disable any truncation.                     |
| `detect_env_vars` | `[]`                                   | Which environment variable(s) should trigger this module.                                                                  |
| `format`          | `'[$ssh_symbol$hostname]($style) in '` | 组件格式化模板。                                                                                                                   |
| `style`           | `'bold dimmed green'`                  | 此组件的样式。                                                                                                                    |
| `disabled`        | `false`                                | 禁用 `hostname` 组件。                                                                                                          |
| `aliases`         | `{}`                                   | Translate system hostnames to something else. If `trim_at` is specified, only the first part will be matched and replaced. |

### 变量

| 字段         | 示例         | 描述                                                    |
| ---------- | ---------- | ----------------------------------------------------- |
| hostname   | `computer` | The hostname of the computer                          |
| style\*    |            | Mirrors the value of option `style`                   |
| ssh_symbol | `'🌏 '`    | The symbol to represent when connected to SSH session |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

#### Always show the hostname

```toml
# ~/.config/starship.toml

[hostname]
ssh_only = false
format = '[$ssh_symbol](bold blue) on [$hostname](bold red) '
trim_at = '.companyname.com'
disabled = false
```

#### Hide the hostname in remote tmux sessions

```toml
# ~/.config/starship.toml

[hostname]
ssh_only = false
detect_env_vars = ['!TMUX', 'SSH_CONNECTION']
disabled = false
```

#### Replace the hostname with a nickname

```toml
# ~/.config/starship.toml
[hostname]
aliases = { "Max's MacBook Pro" = "home" }
```
