# Red

By default the `red` module shows the currently installed version of [Red](https://www.red-lang.org/).
Le module sera affiché si l'une de ces conditions est remplie:

- The current directory contains a file with `.red` or `.reds` extension

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🔺 '`                              | Une chaîne de caractères représentant le symbole de Red.                       |
| `detect_extensions` | `['red', 'reds']`                    | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `[]`                                 | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `style`             | `'red bold'`                         | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `red` module.                                                     |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v2.5.1` | The version of `red`                   |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[red]
symbol = '🔴 '
```
