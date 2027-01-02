# Local IP

The `localip` module shows the IPv4 address of the primary network interface.

> [!TIP] This module is disabled by default.
> Чтобы включить его, установите `disabled` на `false` в файле конфигурации.

### Опции

| Параметр   | По умолчанию              | Описание                                               |
| ---------- | ------------------------- | ------------------------------------------------------ |
| `ssh_only` | `true`                    | Only show IP address when connected to an SSH session. |
| `format`   | `'[$localipv4]($style) '` | Формат модуля.                                         |
| `style`    | `'bold yellow'`           | Стиль модуля.                                          |
| `disabled` | `true`                    | Disables the `localip` module.                         |

### Переменные

| Переменная | Пример       | Описание                            |
| ---------- | ------------ | ----------------------------------- |
| localipv4  | 192.168.1.13 | Contains the primary IPv4 address   |
| style\*    |              | Отражает значение параметра `style` |

\*: Эта переменная может использоваться только в качестве части строки style

### Пример

```toml
# ~/.config/starship/config.toml

[localip]
ssh_only = false
format = '@[$localipv4](bold red) '
disabled = false
```
