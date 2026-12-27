# Hostname

Mô đun `hostname` hiển thị hostnam hệ thống.

### Các tuỳ chọn

| Tuỳ chọn          | Mặc định                               | Mô tả                                                                                                                              |
| ----------------- | -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `ssh_only`        | `true`                                 | Chỉ hiển thị hostname khi được kết nối tới một phiên SSH.                                                                          |
| `ssh_symbol`      | `'🌐 '`                                | A format string representing the symbol when connected to SSH session.                                                             |
| `trim_at`         | `'.'`                                  | Chuỗi mà hostname được cắt ngắn, sau khi khớp lần đầu tiên. `'.'` will stop after the first dot. `''` will disable any truncation. |
| `detect_env_vars` | `[]`                                   | Which environment variable(s) should trigger this module.                                                                          |
| `format`          | `'[$ssh_symbol$hostname]($style) in '` | Định dạng cho module.                                                                                                              |
| `style`           | `'bold dimmed green'`                  | Kiểu cho module.                                                                                                                   |
| `disabled`        | `false`                                | Vô hiệu `hastname` module.                                                                                                         |
| `aliases`         | `{}`                                   | Translate system hostnames to something else. If `trim_at` is specified, only the first part will be matched and replaced.         |

### Các biến

| Biến       | Ví dụ      | Mô tả                                                 |
| ---------- | ---------- | ----------------------------------------------------- |
| hostname   | `computer` | The hostname of the computer                          |
| style\*    |            | Giá trị ghi đè của `style`                            |
| ssh_symbol | `'🌏 '`    | The symbol to represent when connected to SSH session |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Các ví dụ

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
