# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### Opções

| Opções     | Padrão                        | Descrição                                                    |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `símbolo`  | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | O estilo do módulo.                                          |
| `format`   | `'[$symbol($name )]($style)'` | O formato do módulo.                                         |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### Variáveis

| Variável | Exemplo     | Descrição                         |
| -------- | ----------- | --------------------------------- |
| name     | `localhost` | The name of the NATS context      |
| symbol   |             | Espelha o valor da opção `symbol` |
| style\*  |             | Espelha o valor da opção `style`  |

### Exemplo

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
