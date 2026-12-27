# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### Opciones

| Opción     | Predeterminado                | Descripción                                                  |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `simbol`   | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | El estilo del módulo.                                        |
| `format`   | `'[$symbol($name )]($style)'` | El formato del módulo.                                       |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### Variables

| Variable | Ejemplo     | Descripción                            |
| -------- | ----------- | -------------------------------------- |
| name     | `localhost` | The name of the NATS context           |
| symbol   |             | Refleja el valor de la opción `symbol` |
| style\*  |             | Refleja el valor de la opción `style`  |

### Ejemplo

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
