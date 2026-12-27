# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### Optionen

| Option     | Standartwert                  | Beschreibung                                                 |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `Symbol`   | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | Stil für dieses Modul.                                       |
| `format`   | `'[$symbol($name )]($style)'` | Das Format für das Modul.                                    |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### Variables

| Variable | Beispiel    | Beschreibung                          |
| -------- | ----------- | ------------------------------------- |
| name     | `localhost` | The name of the NATS context          |
| Symbol   |             | Spiegelt den Wert der Option `symbol` |
| style\*  |             | Spiegelt den Wert der Option `style`  |

### Beispiel

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
