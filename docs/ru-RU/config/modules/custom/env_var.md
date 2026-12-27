# Переменная Окружения

The `env_var` module displays the current value of a selected environment variables.
Модуль будет показан только в том случае, если любое из следующих условий соблюдено:

- Опция `variable` соответствует существующей переменной среды
- Опция `variable` не определена, но определена опция `default`

> [!TIP] The order in which env_var modules are shown can be individually set by including `${env_var.foo}` in the top level `format` (as it includes a dot, you need to use `${...}`).
> By default, the `env_var` module will simply show all env_var modules in the order they were defined.

> [!TIP] Multiple environmental variables can be displayed by using a `.`. (see example) If the `variable` configuration option is not set, the module will display value of variable under the name of text after the `.` character.
>
> Example: following configuration will display value of USER environment variable
>
> ```toml
>
> # ~/.config/starship.toml
>
> [env_var.USER] default = 'unknown user' ```
> ```

### Опции

| Параметр           | По умолчанию                          | Описание                                                                                    |
| ------------------ | ------------------------------------- | ------------------------------------------------------------------------------------------- |
| `symbol`           | `""`                                  | Символ, используемый перед отображением значения переменной.                                |
| `переменная`       |                                       | Отображаемая переменная окружения.                                                          |
| `по умолчанию`     |                                       | Значение отображаемое, когда выбранная переменная не определена.                            |
| `format`           | `"with [$symbol$env_value]($style) "` | Формат модуля.                                                                              |
| `описание`         | `"<env_var module>"`                  | The description of the module that is shown when running `starship explain`.                |
| `disabled`         | `false`                               | Отключает модуль `env_var`.                                                                 |
| `style`            | `"black bold dimmed"`                 | Стиль модуля.                                                                               |
| `unsafe_no_escape` | `false`                               | When set, the variable value is printed unescaped, so shell prompt codes in it take effect. |

### Переменные

| Переменная | Пример                                      | Описание                                   |
| ---------- | ------------------------------------------- | ------------------------------------------ |
| env_value  | `Windows NT` (if _variable_ would be `$OS`) | The environment value of option `variable` |
| symbol     |                                             | Отражает значение параметра `symbol`       |
| style\*    |                                             | Отражает значение параметра `style`        |

\*: Эта переменная может использоваться только в качестве части строки style

### Пример

```toml
# ~/.config/starship.toml

[env_var]
variable = 'SHELL'
default = 'unknown shell'
```

Displaying multiple environmental variables:

```toml
# ~/.config/starship.toml

[env_var.SHELL]
variable = 'SHELL'
default = 'unknown shell'
[env_var.USER]
default = 'unknown user'
```
