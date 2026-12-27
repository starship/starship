# Quarto

The `quarto` module shows the current installed version of Quarto used in a project.

Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `_quarto.yml` file
- The current directory contains any `*.qmd` file

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'⨁ '`                               | A format string representing the symbol of Quarto                              |
| `style`             | `'bold #75AADB'`                     | Le style pour le module.                                                       |
| `detect_extensions` | `['qmd']`                            | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['_quarto.yml']`                    | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `disabled`          | `false`                              | Disables the `quarto` module.                                                  |

### Variables

| Variable | Exemple   | Description                            |
| -------- | --------- | -------------------------------------- |
| version  | `1.4.549` | The version of `quarto`                |
| symbole  |           | Reflète la valeur de l'option `symbol` |
| style\*  |           | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style
