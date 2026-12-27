# Google Cloud (`gcloud`)

Модуль `gcloud` показує поточну конфігурацію для [`gcloud`](https://cloud.google.com/sdk/gcloud) CLI.
Він базується на файлі `~/.config/gcloud/active_config` та на `~/.config/gcloud/configurations/config_{CONFIG NAME}` і на змінній середовища  `CLOUDSDK_CONFIG`.
Змінні середовища `CLOUDSDK_CORE_PROJECT` та `CLOUDSDK_COMPUTE_REGION`, якщо вони встановлені, замінюють значення `project` та `region` з активної конфігурації, повторюючи поведінку самого `gcloud`.

Коли модуль увімкнено, він завжди буде активним, якщо не встановлено параметр `detect_env_vars`, в такому випадку модуль буде активним лише коли буде встановлено одну зі змінних середовища.

### Параметри

| Параметр          | Стандартно                                               | Опис                                                                      |
| ----------------- | -------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`          | `'on [$symbol$account(@$domain)(\($region\))]($style) '` | Формат модуля.                                                            |
| `символ`          | `'☁️  '`                                                 | Символ, який використовується під час показу перед поточним профілем GCP. |
| `region_aliases`  | `{}`                                                     | Таблиця псевдонімів регіону для показу на додачу до назви GCP.            |
| `project_aliases` | `{}`                                                     | Таблиця псевдонімів проєкту для показу на додачу до назви GCP.            |
| `detect_env_vars` | `[]`                                                     | Які змінні середовища повинні запускати цей модуль                        |
| `style`           | `'bold blue'`                                            | Стиль модуля.                                                             |
| `disabled`        | `false`                                                  | Вимикає модуль `gcloud`.                                                  |

### Змінні

| Змінна  | Приклад       | Опис                                                           |
| ------- | ------------- | -------------------------------------------------------------- |
| region  | `us-central1` | Поточний регіон GCP                                            |
| account | `foo`         | Поточний профіль GCP                                           |
| domain  | `example.com` | Поточний домен профілю GCP                                     |
| project |               | Поточний проєкт GCP                                            |
| active  | `стандартно`  | Назва активної конфігурації з `~/.config/gcloud/active_config` |
| symbol  |               | Віддзеркалює значення параметра `style`                        |
| style\* |               | Віддзеркалює значення параметра `style`                        |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклади

#### Показувати обліковий запис та проєкт

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
```

#### Показувати тільки назву активної конфігурації

```toml
# ~/.config/starship.toml

[gcloud]
format = '[$symbol$active]($style) '
style = 'bold yellow'
```

#### Показувати обліковий запис та псевдо регіону

```toml
# ~/.config/starship.toml

[gcloud]
symbol = '️🇬️ '
[gcloud.region_aliases]
us-central1 = 'uc1'
asia-northeast1 = 'an1'
```

#### Показувати обліковий запис та псевдо проєкту

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
[gcloud.project_aliases]
very-long-project-name = 'vlpn'
```
