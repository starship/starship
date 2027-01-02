# Sudo

The `sudo` module displays if sudo credentials are currently cached.
O módulo vai ser exibido somente se as credenciais estiverem em cache.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções             | Padrão                   | Descrição                                                                   |
| ------------------ | ------------------------ | --------------------------------------------------------------------------- |
| `format`           | `'[as $symbol]($style)'` | O formato do módulo                                                         |
| `símbolo`          | `'🧙 '`                  | O simbolo exibido quando as credenciais estão em cache                      |
| `style`            | `'bold blue'`            | O estilo do módulo.                                                         |
| `allow_windows`    | `false`                  | Desde que o Windows não tem um padrão sudo, o valor padrão é desabilitado.  |
| `disabled`         | `true`                   | Disables the `sudo` module.                                                 |
| `use_legacy_check` | `false`                  | Uses the legacy sudo check for compatibility with older versions of `sudo`. |

### Variáveis

| Variável | Exemplo | Descrição                         |
| -------- | ------- | --------------------------------- |
| symbol   |         | Espelha o valor da opção `symbol` |
| style\*  |         | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[sudo]
style = 'bold green'
symbol = '👩‍💻 '
disabled = false
```

```toml
# On windows
# $HOME\.config\starship\config.toml

[sudo]
allow_windows = true
disabled = false
```
