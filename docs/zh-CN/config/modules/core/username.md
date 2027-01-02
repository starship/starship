# Username 用户名

The `username` module shows active user's username.
此组件将在符合以下任意条件时显示：

- 当前用户是 root/admin
- 当前用户与登录用户不相同
- 用户正通过 SSH 会话连接访问
- 此组件的样式。
- A non-negated entry in `detect_env_vars` names an environment variable that is set; a negated entry suppresses this module when that environment variable is set

> [!TIP] SSH connection is detected by checking environment variables `SSH_CONNECTION`, `SSH_CLIENT`, and `SSH_TTY`. If your SSH host does not set up these variables, one workaround is to set one of them with a dummy value.

### 配置项

| 选项                | 默认值                     | 描述                                                        |
| ----------------- | ----------------------- | --------------------------------------------------------- |
| `style_root`      | `'bold red'`            | The style used when the user is root/admin.               |
| `style_user`      | `'bold yellow'`         | 非 root 用户使用的样式。                                           |
| `detect_env_vars` | `[]`                    | Which environment variable(s) should trigger this module. |
| `format`          | `'[$user]($style) in '` | 组件格式化模板。                                                  |
| `show_always`     | `false`                 | 配置项                                                       |
| `disabled`        | `false`                 | 示例                                                        |
| `aliases`         | `{}`                    | Translate system usernames to something else.             |

### 变量

| 字段      | 示例           | 描述                                                                                          |
| ------- | ------------ | ------------------------------------------------------------------------------------------- |
| `style` | `'red bold'` | Mirrors the value of option `style_root` when root is logged in and `style_user` otherwise. |
| `user`  | `'matchai'`  | The currently logged-in user ID.                                                            |

### 示例

#### Always show the username

```toml
# ~/.config/starship.toml

[username]
style_user = 'white bold'
style_root = 'black bold'
format = 'user: [$user]($style) '
disabled = false
show_always = true
aliases = { "corpuser034g" = "matchai" }
```
