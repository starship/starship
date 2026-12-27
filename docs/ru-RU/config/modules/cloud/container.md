# Container

The `container` module displays a symbol and container name, if inside a container.

### Опции

| Параметр   | По умолчанию                     | Описание                                  |
| ---------- | -------------------------------- | ----------------------------------------- |
| `symbol`   | `'⬢'`                            | The symbol shown, when inside a container |
| `style`    | `'bold red dimmed'`              | Стиль модуля.                             |
| `format`   | `'[$symbol \[$name\]]($style) '` | Формат модуля.                            |
| `disabled` | `false`                          | Disables the `container` module.          |

### Переменные

| Переменная | Пример              | Описание                             |
| ---------- | ------------------- | ------------------------------------ |
| name       | `fedora-toolbox:35` | The name of the container            |
| symbol     |                     | Отражает значение параметра `symbol` |
| style\*    |                     | Отражает значение параметра `style`  |

\*: Эта переменная может использоваться только в качестве части строки style

### Пример

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
