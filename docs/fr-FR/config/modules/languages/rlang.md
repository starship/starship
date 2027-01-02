# R

The `rlang` module shows the currently installed version of [R](https://www.r-project.org/). Le module sera affiché si l'une de ces conditions est remplie:

- The current directory contains a file with the `.R` extension.
- The current directory contains a file with the `.Rd` extension.
- The current directory contains a file with the `.Rmd` extension.
- The current directory contains a file with the `.Rproj` extension.
- The current directory contains a file with the `.Rsx` extension.
- The current directory contains a `DESCRIPTION` file
- The current directory contains a `.Rproj.user` folder

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'📐 '`                              | Une chaîne de caractères représentant le symbole de R.                         |
| `style`             | `'blue bold'`                        | Le style pour le module.                                                       |
| `detect_extensions` | `['R', 'Rd', 'Rmd', 'Rproj', 'Rsx']` | Les extensions qui déclenchent ce module                                       |
| `detect_files`      | `['DESCRIPTION']`                    | Quels fichiers devraient activer ce module                                     |
| `detect_folders`    | `['.Rproj.user']`                    | Quels dossiers devraient activer ce module                                     |
| `disabled`          | `false`                              | Disables the `rlang` module.                                                   |

### Variables

| Variable | Exemple       | Description                            |
| -------- | ------------- | -------------------------------------- |
| version  | `v4.0.5`      | The version of `R`                     |
| symbole  |               | Reflète la valeur de l'option `symbol` |
| style    | `'blue bold'` | Reflète la valeur de l'option `style`  |

### Exemple

```toml
# ~/.config/starship.toml

[rlang]
format = 'with [📐 $version](blue bold) '
```
