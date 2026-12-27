# Elm

The `elm` module shows the currently installed version of [Elm](https://elm-lang.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `elm.json` file
- The current directory contains a `elm-package.json` file
- The current directory contains a `.elm-version` file
- The current directory contains a `elm-stuff` folder
- The current directory contains `*.elm` files

### Options

| Option              | Défaut                                             | Description                                                                    |
| ------------------- | -------------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`               | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                                        | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🌳 '`                                            | Une chaîne de format représentant le symbole d'Elm.                            |
| `detect_extensions` | `['elm']`                                          | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['elm.json', 'elm-package.json', '.elm-version']` | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `['elm-stuff']`                                    | Les dossiers qui activent ce module.                                           |
| `style`             | `'cyan bold'`                                      | Le style pour le module.                                                       |
| `disabled`          | `false`                                            | Disables the `elm` module.                                                     |

### Variables

| Variable | Exemple   | Description                            |
| -------- | --------- | -------------------------------------- |
| version  | `v0.19.1` | The version of `elm`                   |
| symbole  |           | Reflète la valeur de l'option `symbol` |
| style\*  |           | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[elm]
format = 'via [ $version](cyan bold) '
```
