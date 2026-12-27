# Git commit

The `git_commit` module shows the current commit hash and also the tag (if any) of the repo in your current directory.

### Opciones

| Opción               | Predeterminado               | Descripción                                                                                            |
| -------------------- | ---------------------------- | ------------------------------------------------------------------------------------------------------ |
| `commit_hash_length` | `7`                          | La longitud del hash de la confirmación de git mostrado.                                               |
| `format`             | `'[\($hash$tag\)]($style) '` | El formato del módulo.                                                                                 |
| `style`              | `'bold green'`               | El estilo del módulo.                                                                                  |
| `only_detached`      | `true`                       | Only show git commit hash when in detached `HEAD` state                                                |
| `tag_disabled`       | `true`                       | Disables showing tag info in `git_commit` module.                                                      |
| `tag_max_candidates` | `0`                          | How many commits to consider for tag display. El valor por defecto sólo permite coincidencias exactas. |
| `tag_symbol`         | `' 🏷  '`                    | Símbolo de etiqueta prefijando la información mostrada                                                 |
| `disabled`           | `false`                      | Disables the `git_commit` module.                                                                      |

### Variables

| Variable | Ejemplo   | Descripción                                  |
| -------- | --------- | -------------------------------------------- |
| hash     | `b703eb3` | El hash actual de la confirmación de git     |
| etiqueta | `v1.0.0`  | The tag name if showing tag info is enabled. |
| style\*  |           | Refleja el valor de la opción `style`        |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[git_commit]
commit_hash_length = 4
tag_symbol = '🔖 '
```
