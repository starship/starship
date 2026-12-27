# Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### Opções

| Opções     | Padrão                          | Descrição                                                         |
| ---------- | ------------------------------- | ----------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | O formato do módulo.                                              |
| `símbolo`  | `'🛜 '`                         | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`            | O estilo do módulo.                                               |
| `disabled` | `false`                         | Disables the `netns` module.                                      |

### Variáveis

| Variável | Exemplo    | Descrição                                 |
| -------- | ---------- | ----------------------------------------- |
| name     | `my-netns` | The name of the current network namespace |
| symbol   |            | Espelha o valor da opção `symbol`         |
| style\*  |            | Espelha o valor da opção `style`          |

### Exemplo

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```
