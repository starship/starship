# Status

The `status` module displays the exit code of the previous command.
If $success_symbol is empty (default), the module will be shown only if the exit code is not `0`.
O código de status será convertido em um inteiro de 32 bits signed.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções                      | Padrão                                                                         | Descrição                                                                 |
| --------------------------- | ------------------------------------------------------------------------------ | ------------------------------------------------------------------------- |
| `format`                    | `'[$symbol$status]($style) '`                                                  | O formato do módulo                                                       |
| `símbolo`                   | `'❌'`                                                                          | O simbolo exibido no erro de programa                                     |
| `success_symbol`            | `''`                                                                           | O simbolo exibido no sucesso de programa                                  |
| `not_executable_symbol`     | `'🚫'`                                                                         | O simbolo exibido quando o arquivo não é executável                       |
| `not_found_symbol`          | `'🔍'`                                                                         | O simbolo exibido quando o comando não é encontrado                       |
| `sigint_symbol`             | `'🧱'`                                                                         | O simbolo exibido no SIGINT (Ctrl + c)                                    |
| `signal_symbol`             | `'⚡'`                                                                          | O simbolo exibido em qualquer sinal                                       |
| `style`                     | `'bold red'`                                                                   | O estilo do módulo.                                                       |
| `success_style`             |                                                                                | The style used on program success (defaults to `style` if unset).         |
| `failure_style`             |                                                                                | The style used on program failure (defaults to `style` if unset).         |
| `recognize_signal_code`     | `true`                                                                         | Habilita o mapeamento de sinais para códigos de saída                     |
| `map_symbol`                | `false`                                                                        | Habilita o mapeamento de símbolos para códigos de saída                   |
| `pipestatus`                | `false`                                                                        | Habilita o relatório de pipestatus                                        |
| `pipestatus_separator`      | <code>&vert;</code>                                                            | O símbolo usado para separar segmentos de pipestatus (suporta formatação) |
| `pipestatus_format`         | `'\[$pipestatus\] => [$symbol$common_meaning$signal_name$maybe_int]($style) '` | O formato do módulo quando o comando é um pipeline                        |
| `pipestatus_segment_format` |                                                                                | When specified, replaces `format` when formatting pipestatus segments     |
| `disabled`                  | `true`                                                                         | Disables the `status` module.                                             |

### Variáveis

| Variável       | Exemplo | Descrição                                                                                                |
| -------------- | ------- | -------------------------------------------------------------------------------------------------------- |
| status         | `127`   | O codígo de saída do último comando                                                                      |
| hex_status     | `0x7F`  | O codígo de saída do último comando em hex                                                               |
| int            | `127`   | O codígo de saída do último comando                                                                      |
| common_meaning | `ERROR` | Significa que o código não é um sinal                                                                    |
| signal_number  | `9`     | Número do sinal correspondente ao código de saída, apenas se sinalizado                                  |
| signal_name    | `KILL`  | Nome do sinal correspondente ao código de saída, apenas se for sinalizado                                |
| maybe_int      | `7`     | Contém o código de saída quando nenhum significado for encontrado                                        |
| pipestatus     |         | Exibição do pipeline de programas com os códigos de saída, este é apenas disponível no pipestatus_format |
| symbol         |         | Espelha o valor da opção `symbol`                                                                        |
| style\*        |         | Mirrors the value of option `success_style` on program success and `failure_style` otherwise             |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[status]
style = 'bg:blue'
symbol = '🔴 '
success_symbol = '🟢 SUCCESS'
format = '[\[$symbol$common_meaning$signal_name$maybe_int\]]($style) '
map_symbol = true
disabled = false
```
