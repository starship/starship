# Environment Variable

The `env_var` module displays the current value of a selected environment variable.
A variable is selected by the `variable` configuration option, or for a named module such as
`[env_var.USER]` by the module name when `variable` is not set. The module will be shown only if
any of the following conditions are met:

- The selected environment variable is defined
- The selected environment variable is not defined, but the `default` configuration option is

> [!WARNING]
> The legacy single-instance `[env_var]` configuration is no longer supported.
> Define each environment variable as a named instance, such as `[env_var.SHELL]`.

> [!TIP] Порада
> Порядок показу модулів env_var можна встановити індивідуально, включивши `${env_var.foo}` у `format` верхнього рівня (оскільки він містить крапку, потрібно використовувати `${...}`).
> Типово, модуль `env_var` покаже усі модулі env_var, в тому порядку, в якому вони були визначені.

> [!TIP] Порада
> Кілька змінних середовища можна відобразити за допомогою `.`. (див. приклад) Якщо параметр конфігурації `variable` не встановлено, модуль показуватиме значення змінної під назвою тексту після символу `'.'`.
>
> Приклад: наступна конфігурація показуватиме значення змінної середовища USER
>
> ```toml
>
> # ~/.config/starship.toml
>
> [env_var.USER] default = 'unknown user' ```
> ```

### Параметри

| Параметр           | Стандартно                            | Опис                                                                                        |
| ------------------ | ------------------------------------- | ------------------------------------------------------------------------------------------- |
| `символ`           | `""`                                  | Символ, який знаходиться перед значенням variable.                                          |
| `змінна`           |                                       | Змінна середовища для показу.                                                               |
| `стандартно`       |                                       | Стандартне значення буде показане, якщо змінні для показу не визначені.                     |
| `format`           | `"with [$symbol$env_value]($style) "` | Формат модуля.                                                                              |
| `опис`             | `"<env_var module>"`                  | Опис модуля, який показується під час запуску `starship explain`.                           |
| `disabled`         | `false`                               | Вимикає модуль `env_var`.                                                                   |
| `style`            | `"black bold dimmed"`                 | Стиль модуля.                                                                               |
| `unsafe_no_escape` | `false`                               | When set, the variable value is printed unescaped, so shell prompt codes in it take effect. |

### Змінні

| Змінна    | Приклад                                   | Опис                                             |
| --------- | ----------------------------------------- | ------------------------------------------------ |
| env_value | `Windows NT` (якщо _variable_ буде `$OS`) | Значення змінної оточення з параметра `variable` |
| symbol    |                                           | Віддзеркалює значення параметра `style`          |
| style\*   |                                           | Віддзеркалює значення параметра `style`          |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

```toml
# ~/.config/starship.toml

[env_var.SHELL]
variable = 'SHELL'
default = 'unknown shell'
```

Показ кількох змінних оточення:

```toml
# ~/.config/starship.toml

[env_var.SHELL]
variable = 'SHELL'
default = 'unknown shell'
[env_var.USER]
default = 'unknown user'
```
