# Ветвь Mercurial

The `hg_branch` module shows the active branch and topic of the repo in your current directory.

> [!TIP] This module is disabled by default.
> Чтобы включить его, установите `disabled` на `false` в файле конфигурации.

### Опции

| Параметр            | По умолчанию                              | Описание                                                                                 |
| ------------------- | ----------------------------------------- | ---------------------------------------------------------------------------------------- |
| `symbol`            | `' '`                                    | Символ, используемый перед закладкой hg или именем ветви репозитория в текущем каталоге. |
| `style`             | `'bold purple'`                           | Стиль модуля.                                                                            |
| `format`            | `'on [$symbol$branch(:$topic)]($style) '` | Формат модуля.                                                                           |
| `truncation_length` | `2^63 - 1`                                | Truncates the hg branch / topic name to `N` graphemes                                    |
| `truncation_symbol` | `'…'`                                     | Символ, используемый для обозначения усечения названия ветки.                            |
| `disabled`          | `true`                                    | Отключает модуль `hg_branch`.                                                            |

### Переменные

| Переменная | Пример    | Описание                             |
| ---------- | --------- | ------------------------------------ |
| branch     | `master`  | The active mercurial branch          |
| topic      | `feature` | The active mercurial topic           |
| symbol     |           | Отражает значение параметра `symbol` |
| style\*    |           | Отражает значение параметра `style`  |

\*: Эта переменная может использоваться только в качестве части строки style

### Пример

```toml
# ~/.config/starship.toml

[hg_branch]
format = 'on [🌱 $branch](bold purple)'
truncation_length = 4
truncation_symbol = ''
```
