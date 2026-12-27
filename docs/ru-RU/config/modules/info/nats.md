# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### Опции

| Параметр   | По умолчанию                  | Описание                                                     |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `symbol`   | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | Стиль модуля.                                                |
| `format`   | `'[$symbol($name )]($style)'` | Формат модуля.                                               |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### Переменные

| Переменная | Пример      | Описание                             |
| ---------- | ----------- | ------------------------------------ |
| name       | `localhost` | The name of the NATS context         |
| symbol     |             | Отражает значение параметра `symbol` |
| style\*    |             | Отражает значение параметра `style`  |

### Пример

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
