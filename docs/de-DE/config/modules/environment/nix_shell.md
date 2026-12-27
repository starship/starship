# Nix-Shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
Das Modul wird angezeigt, wenn es sich in einer nix-Shell-Umgebung befindet.

### Optionen

| Option        | Standartwert                                 | Beschreibung                                                          |
| ------------- | -------------------------------------------- | --------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | Das Format für das Modul.                                             |
| `Symbol`      | `'❄️  '`                                     | A format string representing the symbol of nix-shell.                 |
| `style`       | `'bold blue'`                                | Stil für dieses Modul.                                                |
| `impure_msg`  | `'impure'`                                   | A format string shown when the shell is impure.                       |
| `pure_msg`    | `'pure'`                                     | A format string shown when the shell is pure.                         |
| `unknown_msg` | `''`                                         | A format string shown when it is unknown if the shell is pure/impure. |
| `disabled`    | `false`                                      | Deaktiviert das `nix_shell`-Modul.                                    |
| `heuristic`   | `false`                                      | Attempts to detect new `nix shell`-style shells with a heuristic.     |

### Variables

| Variable | Beispiel | Beschreibung                                                                  |
| -------- | -------- | ----------------------------------------------------------------------------- |
| state    | `pure`   | The state of the nix-shell                                                    |
| name     | `lorri`  | The name of the nix-shell                                                     |
| level    | `1`      | The depth level of the nix-shell (Only when using [Lix](https://lix.systems)) |
| Symbol   |          | Spiegelt den Wert der Option `symbol`                                         |
| style\*  |          | Spiegelt den Wert der Option `style`                                          |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
