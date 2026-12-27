# Kubernetes

Показує поточну назву [контексту Kubernetes](https://kubernetes.io/docs/concepts/configuration/organize-cluster-access-kubeconfig/#context) та, якщо це встановлено, простір імен, користувача й назву кластера із файлу kubeconfig.
Простір імен повинен бути встановлений у файлі kubeconfig файл, це можна зробити через `kubectl config set-context starship-context --namespace astronaut`.
Так само можна встановити користувача та  кластер за допомогою `kubectl config set-context starship-context --user starship-user` та `kubectl config set-context context context context --cluster starship-cluster`, відповідно.
Якщо параметр `$KUBECONFIG` встановлено, то модуль буде використовувати його, якщо ні — `~/.kube/config`.

> [!TIP] Порада
> Типово цей модуль вимкнено.
> Щоб його увімкнути, встановіть значення параметра `disabled` в `false` у вашому файлі налаштувань.
>
> Коли модуль увімкнено, він завжди буде активним, якщо будь-який з параметрів `detect_env_vars`, `detect_extensions`, `detect_files` або `detect_folders` встановлені,  модуль буде активним тільки в теках, що відповідають умовам або якщо одна зі змінних середовища була встановлена.

### Параметри

> [!WARNING] Попередження
> Параметри `context_aliases` та `user_aliases` є застарілими. Використовуйте `contexts` та, відповідно, `context_alias` та `user_alias`, натомість.

| Параметр            | Стандартно                                         | Опис                                                      |
| ------------------- | -------------------------------------------------- | --------------------------------------------------------- |
| `символ`            | `'☸ '`                                             | Символ, що показується перед Кластером.                   |
| `format`            | `'[$symbol$context( \($namespace\))]($style) in '` | Формат модуля.                                            |
| `style`             | `'cyan bold'`                                      | Стиль модуля.                                             |
| `context_aliases`\* | `{}`                                               | Таблиця контекстних псевдонімів.                          |
| `user_aliases`\*    | `{}`                                               | Таблиця псевдонімів користувача.                          |
| `detect_extensions` | `[]`                                               | Які розширення повинні запускати цей модуль.              |
| `detect_files`      | `[]`                                               | Які імена файлів мають запускати цей модуль.              |
| `detect_folders`    | `[]`                                               | В яких теках цей модуль має запускатись.                  |
| `detect_env_vars`   | `[]`                                               | Які змінні середовища повинні запускати цей модуль        |
| `contexts`          | `[]`                                               | Кастомізовані стилі та символи для конкретних контекстів. |
| `disabled`          | `true`                                             | Вимикає модуль `kubernetes`.                              |

\*: Цей параметр є застарілими, додайте `contexts`, відповідно, `context_alias` та `user_alias`, натомість.

Для налаштування стилю модуля для конкретних середовищ використовуйте наступну конфігурацію як частину списку `contexts`:

| Змінна            | Опис                                                                                                      |
| ----------------- | --------------------------------------------------------------------------------------------------------- |
| `context_pattern` | **Обовʼязково** Регулярний вираз, що повертає збіг з назвою поточного контексту Kubernetes.               |
| `user_pattern`    | Регулярний вираз, що відповідає поточному імені користувача Kubernetes.                                   |
| `context_alias`   | Псевдонім контексту для показу замість назви повного контексту.                                           |
| `user_alias`      | Псевдонім користувача для показу замість повного імені користувача.                                       |
| `style`           | Стиль для модуля, при використанні цього контексту. Якщо не вказано, використовуватиметься стиль модуля.  |
| `символ`          | Символ для модуля при використанні цього контексту. Якщо не вказано, використовуватиметься символ модуля. |

Зверніть увагу, що всі регулярні вирази виглядають як `^<pattern>$` і мають збігатись з усім рядком. Регулярний вираз `*_pattern` може мати групи, які можуть зазначатись у відповідних аліасах як `$name` та `$N` (дивіться приклад нижче та [документацію rust Regex::replace](https://docs.rs/regex/latest/regex/struct.Regex.html#method.replace)).

### Змінні

| Змінна    | Приклад              | Опис                                               |
| --------- | -------------------- | -------------------------------------------------- |
| context   | `starship-context`   | Поточна назва kubernetes context                   |
| namespace | `starship-namespace` | Якщо встановлено, поточний простір імен kubernetes |
| user      | `starship-user`      | Якщо встановлено, поточний користувач kubernetes   |
| cluster   | `starship-cluster`   | Якщо встановлено, поточний кластер kubernetes      |
| symbol    |                      | Віддзеркалює значення параметра `style`            |
| style\*   |                      | Віддзеркалює значення параметра `style`            |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

```toml
# ~/.config/starship.toml

[kubernetes]
format = 'on [⛵ ($user on )($cluster in )$context \($namespace\)](dimmed green) '
disabled = false
contexts = [
  { context_pattern = "dev.local.cluster.k8s", style = "green", symbol = "💔 " },
]
```

Показує модуль лише у теках, що містять файл `k8s`.

```toml
# ~/.config/starship.toml

[kubernetes]
disabled = false
detect_files = ['k8s']
```

#### Kubernetes Context спец налаштування

Параметр `contexts` використовується для налаштування того, як виглядає назва контексту Kubernetes (стиль та символ), якщо назва збігається з визначеною регулярним виразом.

```toml
# ~/.config/starship.toml

[[kubernetes.contexts]]
# стиль "bold red" + типовий символ, коли назва поточного контексту Kubernetes збігається з "production" *та* поточний користувач
# збігається з "admin_user"
context_pattern = "production"
user_pattern = "admin_user"
style = "bold red"
context_alias = "prod"
user_alias = "admin"

[[kubernetes.contexts]]
# стиль "green" + інший символ, коли назва поточного контексту Kubernetes містить openshift
context_pattern = ".*openshift.*"
style = "green"
symbol = "💔 "
context_alias = "openshift"

[[kubernetes.contexts]]
# Використання груп
# Контекст з GKE, AWS та інших хмарних постачальників зазвичай має додаткову інформацію, наприклад регіон/зону.
# Наступний елемент збігається з форматом GKE format (`gke_projectname_zone_cluster-name`)
# та змінює кожний відповідний kube context на більш зрозумілий формат (`gke-cluster-name`):
context_pattern = "gke_.*_(?P<cluster>[\\w-]+)"
context_alias = "gke-$cluster"
```
