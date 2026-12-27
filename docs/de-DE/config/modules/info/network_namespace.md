# Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### Optionen

| Option     | Standartwert                    | Beschreibung                                                      |
| ---------- | ------------------------------- | ----------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | Das Format für das Modul.                                         |
| `Symbol`   | `'🛜 '`                         | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`            | Stil für dieses Modul.                                            |
| `disabled` | `false`                         | Disables the `netns` module.                                      |

### Variables

| Variable | Beispiel   | Beschreibung                              |
| -------- | ---------- | ----------------------------------------- |
| name     | `my-netns` | The name of the current network namespace |
| Symbol   |            | Spiegelt den Wert der Option `symbol`     |
| style\*  |            | Spiegelt den Wert der Option `style`      |

### Beispiel

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```
