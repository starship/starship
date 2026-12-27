# Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### Опции

| Параметр   | По умолчанию                    | Описание                                                          |
| ---------- | ------------------------------- | ----------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | Формат модуля.                                                    |
| `symbol`   | `'🛜 '`                         | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`            | Стиль модуля.                                                     |
| `disabled` | `false`                         | Disables the `netns` module.                                      |

### Переменные

| Переменная | Пример     | Описание                                  |
| ---------- | ---------- | ----------------------------------------- |
| name       | `my-netns` | The name of the current network namespace |
| symbol     |            | Отражает значение параметра `symbol`      |
| style\*    |            | Отражает значение параметра `style`       |

### Пример

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```
