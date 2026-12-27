# Имя хоста

Модуль `hostname` отображает имя системы (хоста).

### Опции

| Параметр          | По умолчанию                           | Описание                                                                                                                                       |
| ----------------- | -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `ssh_only`        | `true`                                 | Показывать имя хоста только при подключении через SSH.                                                                                         |
| `ssh_symbol`      | `'🌐 '`                                | A format string representing the symbol when connected to SSH session.                                                                         |
| `trim_at`         | `'.'`                                  | Символы, по которую имя хоста будет сокращено после первого совпадения. `'.'` will stop after the first dot. `''` will disable any truncation. |
| `detect_env_vars` | `[]`                                   | Which environment variable(s) should trigger this module.                                                                                      |
| `format`          | `'[$ssh_symbol$hostname]($style) in '` | Формат модуля.                                                                                                                                 |
| `style`           | `'bold dimmed green'`                  | Стиль модуля.                                                                                                                                  |
| `disabled`        | `false`                                | Отключает модуль `hostname`.                                                                                                                   |
| `aliases`         | `{}`                                   | Translate system hostnames to something else. If `trim_at` is specified, only the first part will be matched and replaced.                     |

### Переменные

| Переменная | Пример     | Описание                                              |
| ---------- | ---------- | ----------------------------------------------------- |
| имя хоста  | `computer` | The hostname of the computer                          |
| style\*    |            | Отражает значение параметра `style`                   |
| ssh_symbol | `'🌏 '`    | The symbol to represent when connected to SSH session |

\*: Эта переменная может использоваться только в качестве части строки style

### Примеры

#### Always show the hostname

```toml
# ~/.config/starship.toml

[hostname]
ssh_only = false
format = '[$ssh_symbol](bold blue) on [$hostname](bold red) '
trim_at = '.companyname.com'
disabled = false
```

#### Hide the hostname in remote tmux sessions

```toml
# ~/.config/starship.toml

[hostname]
ssh_only = false
detect_env_vars = ['!TMUX', 'SSH_CONNECTION']
disabled = false
```

#### Replace the hostname with a nickname

```toml
# ~/.config/starship.toml
[hostname]
aliases = { "Max's MacBook Pro" = "home" }
```
