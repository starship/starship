# Métriques Git

The `git_metrics` module will show the number of added and deleted lines in
the current git repository.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Options

| Option               | Défaut                                                       | Description                                                                                                                   |
| -------------------- | ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `added_style`        | `'bold green'`                                               | Le style pour le compte des ajouts.                                                                                           |
| `deleted_style`      | `'bold red'`                                                 | Le style pour le compte des suppressions.                                                                                     |
| `only_nonzero_diffs` | `true`                                                       | Afficher le statut seulement pour les items modifiés.                                                                         |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | Format du module.                                                                                                             |
| `disabled`           | `true`                                                       | Disables the `git_metrics` module.                                                                                            |
| `ignore_submodules`  | `false`                                                      | Ignore changes to submodules (only applies when the Git executable is used)                                                   |
| `mode`               | `"all"`                                                      | Controls how changes are counted: `"unstaged"` counts only unstaged changes; `"all"` counts both staged and unstaged changes. |

### Variables

| Variable        | Exemple | Description                                 |
| --------------- | ------- | ------------------------------------------- |
| added           | `1`     | Le nombre de lignes ajoutées                |
| deleted         | `2`     | Le nombre de lignes supprimées              |
| added_style\*   |         | Mirrors the value of option `added_style`   |
| deleted_style\* |         | Mirrors the value of option `deleted_style` |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[git_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
mode = "all"
```
