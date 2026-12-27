# Nix-shell

Модуль `nix_shell` показує середовище [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html).
Модуль буде показано, коли ви перебуваєте в середовищі nix-shell.

### Параметри

| Параметр      | Стандартно                                   | Опис                                                                 |
| ------------- | -------------------------------------------- | -------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | Формат модуля.                                                       |
| `символ`      | `'❄️  '`                                     | Формат рядка, що представляє символ nix-shell.                       |
| `style`       | `'bold blue'`                                | Стиль модуля.                                                        |
| `impure_msg`  | `'impure'`                                   | Формат рядка, який показується, коли оболонка (impure) нечиста.      |
| `pure_msg`    | `'pure'`                                     | Формат рядка, який показується, коли оболонка (pure) чиста.          |
| `unknown_msg` | `''`                                         | Формат рядка, у випадку, коли стан невідомий.                        |
| `disabled`    | `false`                                      | Вимикає модуль `nix_shell`.                                          |
| `heuristic`   | `false`                                      | Намагається визначити новий `nix shell`-стиль евристичними методами. |

### Змінні

| Змінна  | Приклад | Опис                                     |
| ------- | ------- | ---------------------------------------- |
| state   | `pure`  | Стан nix-shell                           |
| name    | `lorri` | Назва nix-shell                          |
| level   | `1`     | Віддзеркалює значення параметра `symbol` |
| symbol  |         | Віддзеркалює значення параметра `style`  |
| style\* |         | Віддзеркалює значення параметра `style`  |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
