# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### Opzioni

| Opzione    | Default                       | Descrizione                                                  |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `symbol`   | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | Lo stile per il modulo.                                      |
| `format`   | `'[$symbol($name )]($style)'` | The format for the module.                                   |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### Variables

| Variable | Esempio     | Descrizione                          |
| -------- | ----------- | ------------------------------------ |
| name     | `localhost` | The name of the NATS context         |
| symbol   |             | Mirrors the value of option `symbol` |
| style\*  |             | Mirrors the value of option `style`  |

### Esempio

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
