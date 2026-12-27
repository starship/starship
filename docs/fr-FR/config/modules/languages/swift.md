# Swift

By default the `swift` module shows the currently installed version of [Swift](https://swift.org/).
Le module sera affiché si l'une de ces conditions est remplie:

- The current directory contains a `Package.swift` file
- The current directory contains a file with the `.swift` extension

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🐦 '`                              | Une chaîne de caractères représentant le symbole de Swift                      |
| `detect_extensions` | `['swift']`                          | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['Package.swift']`                  | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold 202'`                         | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `swift` module.                                                   |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v5.2.4` | The version of `swift`                 |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[swift]
format = 'via [🏎  $version](red bold)'
```
