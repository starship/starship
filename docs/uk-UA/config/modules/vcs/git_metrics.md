# Git Metrics

Модуль `git_metrics` покаже кількість доданих та видалених рядків у поточному репозиторії git.

> [!TIP] Порада
> Типово цей модуль вимкнено.
> Щоб його увімкнути, встановіть значення параметра `disabled` в `false` у вашому файлі налаштувань.

### Параметри

| Параметр             | Стандартно                                                   | Опис                                                                                                                          |
| -------------------- | ------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| `added_style`        | `'bold green'`                                               | Стиль для показу кількості доданих рядків.                                                                                    |
| `deleted_style`      | `'bold red'`                                                 | Стиль для показу кількості видалених рядків.                                                                                  |
| `only_nonzero_diffs` | `true`                                                       | Показувати стан лише для змінених елементів.                                                                                  |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | Формат модуля.                                                                                                                |
| `disabled`           | `true`                                                       | Вимикає модуль `git_metrics`.                                                                                                 |
| `ignore_submodules`  | `false`                                                      | Ignore changes to submodules (only applies when the Git executable is used)                                                   |
| `mode`               | `"all"`                                                      | Controls how changes are counted: `"unstaged"` counts only unstaged changes; `"all"` counts both staged and unstaged changes. |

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

[git_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
mode = "all"
```
