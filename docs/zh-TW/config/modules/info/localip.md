# Local IP

The `localip` module shows the IPv4 address of the primary network interface.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項         | 預設                        | 說明                                                     |
| ---------- | ------------------------- | ------------------------------------------------------ |
| `ssh_only` | `true`                    | Only show IP address when connected to an SSH session. |
| `format`   | `'[$localipv4]($style) '` | 此模組的格式。                                                |
| `style`    | `'bold yellow'`           | 這個模組的風格。                                               |
| `disabled` | `true`                    | Disables the `localip` module.                         |

### 變數

| 變數        | 範例           | 說明                                |
| --------- | ------------ | --------------------------------- |
| localipv4 | 192.168.1.13 | Contains the primary IPv4 address |
| style\*   |              | 對應 `style` 選項的設定值                 |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship/config.toml

[localip]
ssh_only = false
format = '@[$localipv4](bold red) '
disabled = false
```
