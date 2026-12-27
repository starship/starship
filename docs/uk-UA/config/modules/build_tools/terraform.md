# Terraform

Модуль `terraform` показує поточний вибраний [робочий простір Terraform](https://www.terraform.io/docs/language/state/workspaces.html) та його версію.
Він підтримує як Hashicorp Terraform, так і OpenTofu для виявлення версій.

> [!TIP] Порада
> Типово версія Terraform/OpenTofu не показується, оскільки це повільно для поточних версій Terraform, коли використовується багато втулків.
> Якщо ви все ще хочете увімкнути показ версії, [дивіться  приклад нижче](#with-terraform-version).

Типово, модуль показується, якщо виконується будь-яка з наступних умов:

- Поточна тека містить теку `.terraform`
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### Параметри

| Параметр            | Стандартно                                              | Опис                                                              |
| ------------------- | ------------------------------------------------------- | ----------------------------------------------------------------- |
| `format`            | `'via [$symbol$workspace]($style) '`                    | Формат рядка модуля.                                              |
| `version_format`    | `'v${raw}'`                                             | Формат версії. Доступні змінні `raw`, `major`, `minor` та `patch` |
| `символ`            | `'💠 '`                                                 | Формат рядка, що відображається перед робочою областю terraform.  |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | Які розширення повинні запускати цей модуль.                      |
| `detect_files`      | `[]`                                                    | Які імена файлів мають запускати цей модуль.                      |
| `detect_folders`    | `['.terraform']`                                        | В яких теках цей модуль має запускатись.                          |
| `style`             | `'bold 105'`                                            | Стиль модуля.                                                     |
| `disabled`          | `false`                                                 | Вимикає модуль `terraform`.                                       |
| `commands`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | Як визначити версію Terraform.                                    |

### Змінні

| Змінна    | Приклад      | Опис                                    |
| --------- | ------------ | --------------------------------------- |
| version   | `v0.12.24`   | Версія `terraform`                      |
| workspace | `стандартно` | Поточна робоча область Terraform        |
| symbol    |              | Віддзеркалює значення параметра `style` |
| style\*   |              | Віддзеркалює значення параметра `style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

#### With Terraform Version {#with-terraform-version}

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$version $workspace]($style) '
```

#### Без версії Terraform {#without-terraform-version}

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$workspace]($style) '
```
