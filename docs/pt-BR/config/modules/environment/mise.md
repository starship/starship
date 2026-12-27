# Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções              | Padrão                                                               | Descrição                                         |
| ------------------- | -------------------------------------------------------------------- | ------------------------------------------------- |
| `símbolo`           | `'mise '`                                                            | The symbol used before displaying _mise_ health.  |
| `style`             | `'bold purple'`                                                      | O estilo do módulo.                               |
| `format`            | `'on [$symbol$health]($style) '`                                     | O formato do módulo.                              |
| `detect_extensions` | `[]`                                                                 | Quais extensões devem ativar este módulo.         |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | Quais nomes de arquivos devem ativar este módulo. |
| `detect_folders`    | `['.mise']`                                                          | Quais pastas devem ativar este módulo.            |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.     |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.   |
| `disabled`          | `true`                                                               | Disables the `mise` module.                       |

### Variáveis

| Variável | Exemplo   | Descrição                         |
| -------- | --------- | --------------------------------- |
| health   | `healthy` | The health of _mise_              |
| symbol   |           | Espelha o valor da opção `symbol` |
| style\*  |           | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```
