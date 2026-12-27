# VCSH

The `vcsh` module displays the current active [VCSH](https://github.com/RichiH/vcsh) repository.
The module will be shown only if a repository is currently in use.

### Optionen

| Option     | Standartwert                     | Beschreibung                                           |
| ---------- | -------------------------------- | ------------------------------------------------------ |
| `Symbol`   | `''`                             | The symbol used before displaying the repository name. |
| `style`    | `'bold yellow'`                  | Stil für dieses Modul.                                 |
| `format`   | `'vcsh [$symbol$repo]($style) '` | Das Format für das Modul.                              |
| `disabled` | `false`                          | Disables the `vcsh` module.                            |

### Variables

| Variable | Beispiel                                    | Beschreibung                          |
| -------- | ------------------------------------------- | ------------------------------------- |
| repo     | `dotfiles` if in a VCSH repo named dotfiles | The active repository name            |
| Symbol   |                                             | Spiegelt den Wert der Option `symbol` |
| style\*  | `black bold dimmed`                         | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[vcsh]
format = '[🆅 $repo](bold blue) '
```
