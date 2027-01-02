# Azure

Модуль `azure` показує поточну підписку Azure. Інформація заснована на назві стандартної підписки або імені користувача, як визначено у файлі `~/.azure/azureProfile.json`.

> [!TIP] Порада
> Типово цей модуль вимкнено.
> Щоб його увімкнути, встановіть значення параметра `disabled` в `false` у вашому файлі налаштувань.

### Параметри

| Змінна                 | Стандартно                               | Опис                                                                                  |
| ---------------------- | ---------------------------------------- | ------------------------------------------------------------------------------------- |
| `format`               | `'on [$symbol($subscription)]($style) '` | Формат для модуля Azure.                                                              |
| `символ`               | `'󰠅 '`                                  | Символ, який використовується.                                                        |
| `style`                | `'blue bold'`                            | Стиль, який використовується.                                                         |
| `disabled`             | `true`                                   | Вимикає модуль `azure`.                                                               |
| `subscription_aliases` | `{}`                                     | Table of subscription name aliases to display instead of the Azure subscription name. |

### Приклади

#### Показ назви підписки

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = 'on [$symbol($subscription)]($style) '
symbol = '󰠅 '
style = 'blue bold'
```

#### Показ імені користувача

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = "on [$symbol($username)]($style) "
symbol = "󰠅 "
style = "blue bold"
```

#### Показ псевдонімів підписки

```toml
# ~/.config/starship.toml

[azure]
disabled = false

[azure.subscription_aliases]
very-long-subscription-name = 'vlsn'
```
