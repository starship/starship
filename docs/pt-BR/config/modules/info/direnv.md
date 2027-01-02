# Direnv

The `direnv` module shows the status of the current rc file if one is present. The status includes the path to the rc file, whether it is loaded, and whether it has been allowed by `direnv`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções              | Padrão                                 | Descrição                                             |
| ------------------- | -------------------------------------- | ----------------------------------------------------- |
| `format`            | `'[$symbol$loaded/$allowed]($style) '` | O formato do módulo.                                  |
| `símbolo`           | `'direnv '`                            | The symbol used before displaying the direnv context. |
| `style`             | `'bold bright-yellow'`                 | O estilo do módulo.                                   |
| `disabled`          | `true`                                 | Disables the `direnv` module.                         |
| `detect_extensions` | `[]`                                   | Quais extensões devem ativar este módulo.             |
| `detect_files`      | `['.envrc']`                           | Quais nomes de arquivos devem ativar este módulo.     |
| `detect_folders`    | `[]`                                   | Quais pastas devem ativar este módulo.                |
| `detect_env_vars`   | `['DIRENV_FILE']`                      | Quais variáveis de ambiente devem ativar este módulo. |
| `allowed_msg`       | `'allowed'`                            | The message displayed when an rc file is allowed.     |
| `not_allowed_msg`   | `'not allowed'`                        | The message displayed when an rc file is not allowed. |
| `denied_msg`        | `'denied'`                             | The message displayed when an rc file is denied.      |
| `loaded_msg`        | `'loaded'`                             | The message displayed when an rc file is loaded.      |
| `unloaded_msg`      | `'not loaded'`                         | The message displayed when an rc file is not loaded.  |

### Variáveis

| Variável | Exemplo             | Descrição                               |
| -------- | ------------------- | --------------------------------------- |
| loaded   | `loaded`            | Whether the current rc file is loaded.  |
| allowed  | `denied`            | Whether the current rc file is allowed. |
| rc_path  | `/home/test/.envrc` | The current rc file path.               |
| symbol   |                     | Espelha o valor da opção `symbol`.      |
| style\*  | `red bold`          | Espelha o valor da opção `style`.       |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[direnv]
disabled = false
```
