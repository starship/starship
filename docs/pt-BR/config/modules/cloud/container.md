# Container

The `container` module displays a symbol and container name, if inside a container.

### Opções

| Opções     | Padrão                           | Descrição                                         |
| ---------- | -------------------------------- | ------------------------------------------------- |
| `símbolo`  | `'⬢'`                            | O símbolo mostrado, quando dentro de um contêiner |
| `style`    | `'bold red dimmed'`              | O estilo do módulo.                               |
| `format`   | `'[$symbol \[$name\]]($style) '` | O formato do módulo.                              |
| `disabled` | `false`                          | Disables the `container` module.                  |

### Variáveis

| Variável | Exemplo             | Descrição                         |
| -------- | ------------------- | --------------------------------- |
| name     | `fedora-toolbox:35` | O nome do contêiner               |
| symbol   |                     | Espelha o valor da opção `symbol` |
| style\*  |                     | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
