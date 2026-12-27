# VCSH

The `vcsh` module displays the current active [VCSH](https://github.com/RichiH/vcsh) repository.
The module will be shown only if a repository is currently in use.

### Options

| Option     | Défaut                           | Description                                          |
| ---------- | -------------------------------- | ---------------------------------------------------- |
| `symbole`  | `''`                             | Le symbole utilisé avant d'afficher le nom du dépôt. |
| `style`    | `'bold yellow'`                  | Le style pour le module.                             |
| `format`   | `'vcsh [$symbol$repo]($style) '` | Format du module.                                    |
| `disabled` | `false`                          | Disables the `vcsh` module.                          |

### Variables

| Variable | Exemple                                     | Description                            |
| -------- | ------------------------------------------- | -------------------------------------- |
| repo     | `dotfiles` if in a VCSH repo named dotfiles | Le nom du dépôt actif                  |
| symbole  |                                             | Reflète la valeur de l'option `symbol` |
| style\*  | `black bold dimmed`                         | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[vcsh]
format = '[🆅 $repo](bold blue) '
```
