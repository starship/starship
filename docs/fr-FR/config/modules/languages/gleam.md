# Gleam

The `gleam` module shows the currently installed version of [Gleam](https://gleam.run/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `gleam.toml` file
- The current directory contains a file with the `.gleam` extension

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'⭐ '`                               | A format string representing the symbol of Gleam.                              |
| `detect_extensions` | `['gleam']`                          | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['gleam.toml']`                     | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold #FFAFF3'`                     | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `gleam` module.                                                   |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v1.0.0` | The version of `gleam`                 |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[gleam]
format = 'via [⭐ $version](bold red) '
```
