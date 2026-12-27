# Nix-shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
Модуль будет показываться внутри среды nix-shell.

### Опции

| Параметр      | По умолчанию                                 | Описание                                                              |
| ------------- | -------------------------------------------- | --------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | Формат модуля.                                                        |
| `symbol`      | `'❄️  '`                                     | A format string representing the symbol of nix-shell.                 |
| `style`       | `'bold blue'`                                | Стиль модуля.                                                         |
| `impure_msg`  | `'impure'`                                   | A format string shown when the shell is impure.                       |
| `pure_msg`    | `'pure'`                                     | A format string shown when the shell is pure.                         |
| `unknown_msg` | `''`                                         | A format string shown when it is unknown if the shell is pure/impure. |
| `disabled`    | `false`                                      | Отключает модуль `nix_shell`.                                         |
| `heuristic`   | `false`                                      | Attempts to detect new `nix shell`-style shells with a heuristic.     |

### Переменные

| Переменная | Пример  | Описание                                                                      |
| ---------- | ------- | ----------------------------------------------------------------------------- |
| state      | `pure`  | The state of the nix-shell                                                    |
| name       | `lorri` | The name of the nix-shell                                                     |
| level      | `1`     | The depth level of the nix-shell (Only when using [Lix](https://lix.systems)) |
| symbol     |         | Отражает значение параметра `symbol`                                          |
| style\*    |         | Отражает значение параметра `style`                                           |

\*: Эта переменная может использоваться только в качестве части строки style

### Пример

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
