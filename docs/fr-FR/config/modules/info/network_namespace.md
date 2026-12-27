# Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### Options

| Option     | Défaut                          | Description                                                       |
| ---------- | ------------------------------- | ----------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | Format du module.                                                 |
| `symbole`  | `'🛜 '`                         | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`            | Le style pour le module.                                          |
| `disabled` | `false`                         | Disables the `netns` module.                                      |

### Variables

| Variable | Exemple    | Description                               |
| -------- | ---------- | ----------------------------------------- |
| name     | `my-netns` | The name of the current network namespace |
| symbole  |            | Reflète la valeur de l'option `symbol`    |
| style\*  |            | Reflète la valeur de l'option `style`     |

### Exemple

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```
