# Коммит Git

The `git_commit` module shows the current commit hash and also the tag (if any) of the repo in your current directory.

### Опции

| Параметр             | По умолчанию                 | Описание                                                                             |
| -------------------- | ---------------------------- | ------------------------------------------------------------------------------------ |
| `commit_hash_length` | `7`                          | Длина отображаемого хэша коммита git.                                                |
| `format`             | `'[\($hash$tag\)]($style) '` | Формат модуля.                                                                       |
| `style`              | `'bold green'`               | Стиль модуля.                                                                        |
| `only_detached`      | `true`                       | Only show git commit hash when in detached `HEAD` state                              |
| `tag_disabled`       | `true`                       | Disables showing tag info in `git_commit` module.                                    |
| `tag_max_candidates` | `0`                          | How many commits to consider for tag display. The default only allows exact matches. |
| `tag_symbol`         | `' 🏷  '`                    | Tag symbol prefixing the info shown                                                  |
| `disabled`           | `false`                      | Отключает модуль `git_commit`.                                                       |

### Переменные

| Переменная | Пример    | Описание                                     |
| ---------- | --------- | -------------------------------------------- |
| hash       | `b703eb3` | The current git commit hash                  |
| tag        | `v1.0.0`  | The tag name if showing tag info is enabled. |
| style\*    |           | Отражает значение параметра `style`          |

\*: Эта переменная может использоваться только в качестве части строки style

### Пример

```toml
# ~/.config/starship.toml

[git_commit]
commit_hash_length = 4
tag_symbol = '🔖 '
```
