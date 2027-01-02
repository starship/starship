# Local IP

The `localip` module shows the IPv4 address of the primary network interface.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Các tuỳ chọn

| Tuỳ chọn   | Mặc định                  | Mô tả                                                  |
| ---------- | ------------------------- | ------------------------------------------------------ |
| `ssh_only` | `true`                    | Only show IP address when connected to an SSH session. |
| `format`   | `'[$localipv4]($style) '` | Định dạng cho module.                                  |
| `style`    | `'bold yellow'`           | Kiểu cho module.                                       |
| `disabled` | `true`                    | Disables the `localip` module.                         |

### Các biến

| Biến      | Ví dụ        | Mô tả                             |
| --------- | ------------ | --------------------------------- |
| localipv4 | 192.168.1.13 | Contains the primary IPv4 address |
| style\*   |              | Giá trị ghi đè của `style`        |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship/config.toml

[localip]
ssh_only = false
format = '@[$localipv4](bold red) '
disabled = false
```
