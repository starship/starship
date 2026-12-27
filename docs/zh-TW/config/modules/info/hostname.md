# 主機名稱

The `hostname` module shows the system hostname.

### 選項

| 選項                | 預設                                     | 說明                                                                                                                         |
| ----------------- | -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `ssh_only`        | `true`                                 | 只在連接到一個 SSH session 時顯示主機名稱。                                                                                               |
| `ssh_symbol`      | `'🌐 '`                                | A format string representing the symbol when connected to SSH session.                                                     |
| `trim_at`         | `'.'`                                  | 擷取出主機名稱的斷點，以第一個符合的為準。 `'.'` will stop after the first dot. `''` will disable any truncation.                               |
| `detect_env_vars` | `[]`                                   | Which environment variable(s) should trigger this module.                                                                  |
| `format`          | `'[$ssh_symbol$hostname]($style) in '` | 此模組的格式。                                                                                                                    |
| `style`           | `'bold dimmed green'`                  | 這個模組的風格。                                                                                                                   |
| `disabled`        | `false`                                | Disables the `hostname` module.                                                                                            |
| `aliases`         | `{}`                                   | Translate system hostnames to something else. If `trim_at` is specified, only the first part will be matched and replaced. |

### 變數

| 變數         | 範例         | 說明                                                    |
| ---------- | ---------- | ----------------------------------------------------- |
| 主機名稱       | `computer` | The hostname of the computer                          |
| style\*    |            | 對應 `style` 選項的設定值                                     |
| ssh_symbol | `'🌏 '`    | The symbol to represent when connected to SSH session |

\*: 此變數僅能用於 style 字串的一部分

### 範例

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
