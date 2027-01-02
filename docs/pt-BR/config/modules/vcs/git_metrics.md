# Git Metrics

The `git_metrics` module will show the number of added and deleted lines in
the current git repository.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções               | Padrão                                                       | Descrição                                                                                                                     |
| -------------------- | ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `added_style`        | `'bold green'`                                               | O estilo para a contagem de adições.                                                                                          |
| `deleted_style`      | `'bold red'`                                                 | O estilo para a contagem de exclusões.                                                                                        |
| `only_nonzero_diffs` | `true`                                                       | Exibe apenas o status para itens alterados.                                                                                   |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | O formato do módulo.                                                                                                          |
| `disabled`           | `true`                                                       | Disables the `git_metrics` module.                                                                                            |
| `ignore_submodules`  | `false`                                                      | Ignore changes to submodules (only applies when the Git executable is used)                                                   |
| `mode`               | `"all"`                                                      | Controls how changes are counted: `"unstaged"` counts only unstaged changes; `"all"` counts both staged and unstaged changes. |

### Variáveis

| Variável        | Exemplo | Descrição                                   |
| --------------- | ------- | ------------------------------------------- |
| added           | `1`     | O número atual de linhas adicionadas        |
| deleted         | `2`     | O número atual de linhas excluidas          |
| added_style\*   |         | Mirrors the value of option `added_style`   |
| deleted_style\* |         | Mirrors the value of option `deleted_style` |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[git_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
mode = "all"
```
