# OpenStack

Модуль `openstack` показує поточну хмару OpenStack і проєкт. The module
is only active when the `OS_CLOUD` env var is set, in which case it will read the
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files)
to fetch the current project in use.

### Параметри

| Параметр   | Стандартно                                    | Опис                                                                          |
| ---------- | --------------------------------------------- | ----------------------------------------------------------------------------- |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | Формат модуля.                                                                |
| `символ`   | `'☁️  '`                                      | Символ, який використовується під час показу перед поточною хмарою OpenStack. |
| `style`    | `'bold yellow'`                               | Стиль модуля.                                                                 |
| `disabled` | `false`                                       | Вимикає модуль `openstack`.                                                   |

### Змінні

| Змінна  | Приклад | Опис                                    |
| ------- | ------- | --------------------------------------- |
| cloud   | `corp`  | Поточна хмара OpenStack                 |
| project | `dev`   | Поточний проєкт OpenStack               |
| symbol  |         | Віддзеркалює значення параметра `style` |
| style\* |         | Віддзеркалює значення параметра `style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```
