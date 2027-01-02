# Pulumi

Модуль `pulumi` показує імʼя поточного користувача та версію обраного [Pulumi Stack](https://www.pulumi.com/docs/intro/concepts/stack/).

> [!TIP]
> By default the Pulumi version is not shown, since it takes an order of magnitude longer to load than most plugins (~70ms).
> Якщо ви все ще хочете увімкнути показ версії, [дивіться  приклад нижче](#with-pulumi-version).

Типово, модуль показується, якщо виконується будь-яка з наступних умов:

- У поточній теці є або `Pulumi.yaml` або `Pulumi.yml`
- Батьківська тека містить або `Pulumi.yaml` або `Pulumi.yml`, якщо для `search_upwards` не встановлено значення `false`

### Параметри

| Параметр         | Стандартно                                   | Опис                                                              |
| ---------------- | -------------------------------------------- | ----------------------------------------------------------------- |
| `format`         | `'via [$symbol($username@)$stack]($style) '` | Формат рядка модуля.                                              |
| `version_format` | `'v${raw}'`                                  | Формат версії. Доступні змінні `raw`, `major`, `minor` та `patch` |
| `символ`         | `' '`                                       | Формат рядка перед стеком Pulumi.                                 |
| `style`          | `'bold 5'`                                   | Стиль модуля.                                                     |
| `search_upwards` | `true`                                       | Дозволяє шукати файли налаштування pulumi у батьківських теках.   |
| `disabled`       | `false`                                      | Вимикає модуль `pulumi`.                                          |

### Змінні

| Змінна   | Приклад    | Опис                                    |
| -------- | ---------- | --------------------------------------- |
| version  | `v0.12.24` | Версія `pulumi`                         |
| stack    | `dev`      | Поточний стек Pulumi                    |
| username | `alice`    | Поточне імʼя користувача Pulumi         |
| symbol   |            | Віддзеркалює значення параметра `style` |
| style\*  |            | Віддзеркалює значення параметра `style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

#### With Pulumi Version {#with-pulumi-version}

```toml
# ~/.config/starship.toml

[pulumi]
format = '[🛥 ($version )$stack]($style) '
```

#### Без версії Pulumi

```toml
# ~/.config/starship.toml
[pulumi]
symbol = '🛥 '
format = '[$symbol$stack]($style) '
```
