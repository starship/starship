# Container

The `container` module displays a symbol and container name, if inside a container.

### Optionen

| Option     | Standartwert                     | Beschreibung                              |
| ---------- | -------------------------------- | ----------------------------------------- |
| `Symbol`   | `'⬢'`                            | The symbol shown, when inside a container |
| `style`    | `'bold red dimmed'`              | Stil für dieses Modul.                    |
| `format`   | `'[$symbol \[$name\]]($style) '` | Das Format für das Modul.                 |
| `disabled` | `false`                          | Disables the `container` module.          |

### Variables

| Variable | Beispiel            | Beschreibung                          |
| -------- | ------------------- | ------------------------------------- |
| name     | `fedora-toolbox:35` | The name of the container             |
| Symbol   |                     | Spiegelt den Wert der Option `symbol` |
| style\*  |                     | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
