# JJ Metrics

The `jj_metrics` module shows the number of added and deleted lines in the current [Jujutsu](https://docs.jj-vcs.dev/) repository.

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](./vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](./vcs) (not in `format` by default) with `order = ["jj", "git", "..."]`

### Optionen

| Option               | Standartwert                                                 | Beschreibung                          |
| -------------------- | ------------------------------------------------------------ | ------------------------------------- |
| `added_style`        | `'bold green'`                                               | The style for the added count.        |
| `deleted_style`      | `'bold red'`                                                 | The style for the deleted count.      |
| `only_nonzero_diffs` | `true`                                                       | Render status only for changed items. |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | Das Format für das Modul.             |
| `disabled`           | `false`                                                      | Disables the `jj_metrics` module.     |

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

[jj_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
```
