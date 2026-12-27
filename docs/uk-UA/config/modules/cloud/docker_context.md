# Docker Context

Модуль `docker_context` показує поточний [Docker context](https://docs.docker.com/engine/context/working-with-contexts/) якщо його не встановлено у `default` чи `desktop-linux`, або якщо змінні середовища `DOCKER_MACHINE_NAME`, `DOCKER_HOST` або `DOCKER_CONTEXT` встановлені (оскільки вони призначені для перевизначення контексту).

### Параметри

| Параметр            | Стандартно                                                                                   | Опис                                                                                      |
| ------------------- | -------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$context]($style) '`                                                           | Формат модуля.                                                                            |
| `символ`            | `'🐳 '`                                                                                      | Символ, який знаходиться перед Docker context.                                            |
| `only_with_files`   | `true`                                                                                       | Показувати, лише коли є збіг                                                              |
| `detect_extensions` | `[]`                                                                                         | Які розширення мають запускати цей модуль (потрібно щоб в `only_with_files` було true).   |
| `detect_files`      | `['compose.yml', 'compose.yaml', 'docker-compose.yml', 'docker-compose.yaml', 'Dockerfile']` | Які імена файлів мають запускати цей модуль (потрібно щоб в `only_with_files` було true). |
| `detect_folders`    | `[]`                                                                                         | Які теки мають запускати цей модуль (потрібно щоб в `only_with_files` було true).         |
| `style`             | `'blue bold'`                                                                                | Стиль модуля.                                                                             |
| `disabled`          | `false`                                                                                      | Вимикає модуль `docker_context`.                                                          |

### Змінні

| Змінна  | Приклад        | Опис                                    |
| ------- | -------------- | --------------------------------------- |
| context | `test_context` | Поточний docker context                 |
| symbol  |                | Віддзеркалює значення параметра `style` |
| style\* |                | Віддзеркалює значення параметра `style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

```toml
# ~/.config/starship.toml

[docker_context]
format = 'via [🐋 $context](blue bold)'
```
