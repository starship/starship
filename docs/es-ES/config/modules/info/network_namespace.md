# Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### Opciones

| Opción     | Predeterminado                  | Descripción                                                       |
| ---------- | ------------------------------- | ----------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | El formato del módulo.                                            |
| `simbol`   | `'🛜 '`                         | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`            | El estilo del módulo.                                             |
| `disabled` | `false`                         | Disables the `netns` module.                                      |

### Variables

| Variable | Ejemplo    | Descripción                               |
| -------- | ---------- | ----------------------------------------- |
| name     | `my-netns` | The name of the current network namespace |
| symbol   |            | Refleja el valor de la opción `symbol`    |
| style\*  |            | Refleja el valor de la opción `style`     |

### Ejemplo

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```
