# Uso de Memória

The `memory_usage` module shows current system memory and swap usage.

Por padrão o uso do swap é exibido se o total de swap do sistema é diferente de zero.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções      | Padrão                                    | Descrição                                                     |
| ----------- | ----------------------------------------- | ------------------------------------------------------------- |
| `threshold` | `75`                                      | Esconde o uso de memoria a menos que exceda esta porcentagem. |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | O formato do módulo.                                          |
| `símbolo`   | `'🐏 '`                                   | O simbolo usado antes de exibir o uso de memoria.             |
| `style`     | `'white bold dimmed'`                     | O estilo do módulo.                                           |
| `disabled`  | `true`                                    | Disables the `memory_usage` module.                           |

### Variáveis

| Variável     | Exemplo       | Descrição                                         |
| ------------ | ------------- | ------------------------------------------------- |
| ram          | `31GiB/65GiB` | O uso/total de memoria RAM atual do sistema.      |
| ram_pct      | `48%`         | A porcentagem de uso atual da memoria do sistema. |
| swap\*\*     | `1GiB/4GiB`   | O tamanho atual do swap do sistema.               |
| swap_pct\*\* | `77%`         | A porcentagem atual de uso do swap.               |
| symbol       | `🐏`          | Espelha o valor da opção `symbol`                 |
| style\*      |               | Espelha o valor da opção `style`                  |

\*: Esta variável só pode ser usada como parte de uma string de estilo
\*\*: As informações do arquivo SWAP são exibidas apenas se detectadas no sistema atual

### Exemplo

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```
