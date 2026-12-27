# Git Metrics

The `git_metrics` module will show the number of added and deleted lines in the current git repository.

> [!TIP] This module is disabled by default.
> Setze in deiner Konfiguration `disabled` auf `false` um es zu aktivieren.

### Optionen

| Option               | Standartwert                                                 | Beschreibung                                                                                                                  |
| -------------------- | ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `added_style`        | `'bold green'`                                               | The style for the added count.                                                                                                |
| `deleted_style`      | `'bold red'`                                                 | The style for the deleted count.                                                                                              |
| `only_nonzero_diffs` | `true`                                                       | Render status only for changed items.                                                                                         |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | Das Format für das Modul.                                                                                                     |
| `disabled`           | `true`                                                       | Disables the `git_metrics` module.                                                                                            |
| `ignore_submodules`  | `false`                                                      | Ignore changes to submodules                                                                                                  |
| `mode`               | `"all"`                                                      | Controls how changes are counted: `"unstaged"` counts only unstaged changes; `"all"` counts both staged and unstaged changes. |

### Variables

| Variable        | Beispiel | Beschreibung                                |
| --------------- | -------- | ------------------------------------------- |
| added           | `1`      | The current number of added lines           |
| deleted         | `2`      | The current number of deleted lines         |
| added_style\*   |          | Mirrors the value of option `added_style`   |
| deleted_style\* |          | Mirrors the value of option `deleted_style` |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[git_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
mode = "all"
```
