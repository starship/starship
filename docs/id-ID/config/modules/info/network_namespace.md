# Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### Opsi

| Opsi       | Bawaan                          | Deskripsi                                                         |
| ---------- | ------------------------------- | ----------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | Format dari modul.                                                |
| `symbol`   | `'🛜 '`                         | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`            | Gaya penataan untuk modul.                                        |
| `disabled` | `false`                         | Disables the `netns` module.                                      |

### Variabel

| Variabel | Contoh     | Deskripsi                                 |
| -------- | ---------- | ----------------------------------------- |
| name     | `my-netns` | The name of the current network namespace |
| symbol   |            | Menyalin nilai dari opsi `style`          |
| style\*  |            | Menyalin nilai dari opsi `style`          |

### Contoh

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```
