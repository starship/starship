# Fennel

Модуль `fennel ` показує поточну встановлену версію Fennel](https://fennel-lang.org).
When enabled, the module will be shown if any of the following conditions are met:

- Поточна тека містить файл `.fnl`

> [!WARNING]
> The legacy `detect_extentions` typo alias has been removed. Use `detect_extensions` instead.

> [!TIP] Порада
> Типово цей модуль вимкнено.
> Щоб його увімкнути, встановіть значення параметра `disabled` в `false` у вашому файлі налаштувань.

### Параметри

| Параметр            | Стандартно                           | Опис                                                              |
| ------------------- | ------------------------------------ | ----------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Формат модуля.                                                    |
| `version_format`    | `'v${raw}'`                          | Формат версії. Доступні змінні `raw`, `major`, `minor` та `patch` |
| `символ`            | `'🧅 '`                              | Символ, який знаходиться перед версією fennel.                    |
| `style`             | `'bold green'`                       | Стиль модуля.                                                     |
| `detect_extensions` | `['fnl']`                            | Які розширення повинні запускати цей модуль.                      |
| `detect_files`      | `[]`                                 | Які імена файлів мають запускати цей модуль.                      |
| `detect_folders`    | `[]`                                 | В яких теках цей модуль має запускатись.                          |
| `disabled`          | `true`                               | Вимикає модуль `fennel`.                                          |

### Змінні

| Змінна  | Приклад  | Опис                                    |
| ------- | -------- | --------------------------------------- |
| version | `v1.2.1` | Версія `fennel`                         |
| symbol  |          | Віддзеркалює значення параметра `style` |
| style\* |          | Віддзеркалює значення параметра `style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

```toml
# ~/.config/starship.toml

[fennel]
disabled = false
symbol = '⫰ '
```
