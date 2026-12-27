# Commit Git

The `git_commit` module shows the current commit hash and also the tag (if any) of the repo in your current directory.

### Options

| Option               | Défaut                       | Description                                                                          |
| -------------------- | ---------------------------- | ------------------------------------------------------------------------------------ |
| `commit_hash_length` | `7`                          | La longueur du hash affiché du commit git.                                           |
| `format`             | `'[\($hash$tag\)]($style) '` | Format du module.                                                                    |
| `style`              | `'bold green'`               | Le style pour le module.                                                             |
| `only_detached`      | `true`                       | Only show git commit hash when in detached `HEAD` state                              |
| `tag_disabled`       | `true`                       | Disables showing tag info in `git_commit` module.                                    |
| `tag_max_candidates` | `0`                          | How many commits to consider for tag display. The default only allows exact matches. |
| `tag_symbol`         | `' 🏷  '`                    | Symbole préfixant les informations affichées concernant le tag                       |
| `disabled`           | `false`                      | Disables the `git_commit` module.                                                    |

### Variables

| Variable | Exemple   | Description                                  |
| -------- | --------- | -------------------------------------------- |
| hash     | `b703eb3` | Le hash du commit git actuel                 |
| tag      | `v1.0.0`  | The tag name if showing tag info is enabled. |
| style\*  |           | Reflète la valeur de l'option `style`        |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[git_commit]
commit_hash_length = 4
tag_symbol = '🔖 '
```
