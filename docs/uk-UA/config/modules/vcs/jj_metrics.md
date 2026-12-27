# JJ Metrics

The `jj_metrics` module shows the number of added and deleted lines in the current [Jujutsu](https://docs.jj-vcs.dev/) repository.

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](./vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](./vcs) (not in `format` by default) with `order = ["jj", "git", "..."]`

### Параметри

| Параметр             | Стандартно                                                   | Опис                                         |
| -------------------- | ------------------------------------------------------------ | -------------------------------------------- |
| `added_style`        | `'bold green'`                                               | Стиль для показу кількості доданих рядків.   |
| `deleted_style`      | `'bold red'`                                                 | Стиль для показу кількості видалених рядків. |
| `only_nonzero_diffs` | `true`                                                       | Показувати стан лише для змінених елементів. |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | Формат модуля.                               |
| `disabled`           | `false`                                                      | Disables the `jj_metrics` module.            |

### Змінні

| Змінна          | Приклад | Опис                                            |
| --------------- | ------- | ----------------------------------------------- |
| added           | `1`     | Поточна кількість доданих рядків                |
| deleted         | `2`     | Поточна кількість видалених рядків              |
| added_style\*   |         | Віддзеркалює значення параметра `added_style`   |
| deleted_style\* |         | Віддзеркалює значення параметра `deleted_style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

```toml
# ~/.config/starship.toml

[jj_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
```
