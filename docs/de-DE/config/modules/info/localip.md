# Local IP

The `localip` module shows the IPv4 address of the primary network interface.

> [!TIP] This module is disabled by default.
> Setze in deiner Konfiguration `disabled` auf `false` um es zu aktivieren.

### Optionen

| Option     | Standartwert              | Beschreibung                                           |
| ---------- | ------------------------- | ------------------------------------------------------ |
| `ssh_only` | `true`                    | Only show IP address when connected to an SSH session. |
| `format`   | `'[$localipv4]($style) '` | Das Format für das Modul.                              |
| `style`    | `'bold yellow'`           | Stil für dieses Modul.                                 |
| `disabled` | `true`                    | Disables the `localip` module.                         |

### Variables

| Variable  | Beispiel     | Beschreibung                         |
| --------- | ------------ | ------------------------------------ |
| localipv4 | 192.168.1.13 | Contains the primary IPv4 address    |
| style\*   |              | Spiegelt den Wert der Option `style` |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship/config.toml

[localip]
ssh_only = false
format = '@[$localipv4](bold red) '
disabled = false
```
