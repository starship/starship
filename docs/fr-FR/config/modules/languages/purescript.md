# PureScript

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `spago.dhall` file
- The current directory contains a `spago.yaml` file
- The current directory contains a `spago.lock` file
- The current directory contains a file with the `.purs` extension

### Options

| Option              | Défaut                                        | Description                                                                    |
| ------------------- | --------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`          | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                                   | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'<=> '`                                      | Le symbole utilisé avant d'afficher la version de PureScript.                  |
| `detect_extensions` | `['purs']`                                    | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                          | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold white'`                                | Le style pour le module.                                                       |
| `disabled`          | `false`                                       | Disables the `purescript` module.                                              |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `0.13.5` | The version of `purescript`            |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```
