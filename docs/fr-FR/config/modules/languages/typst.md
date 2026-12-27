# Typst

The `typst` module shows the current installed version of Typst used in a project.

Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `template.typ` file
- The current directory contains any `*.typ` file

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'t '`                               | A format string representing the symbol of Typst                               |
| `style`             | `'bold #0093A7'`                     | Le style pour le module.                                                       |
| `detect_extensions` | `['typ']`                            | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['template.typ']`                   | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `disabled`          | `false`                              | Disables the `typst` module.                                                   |

### Variables

| Variable      | Exemple  | Description                                     |
| ------------- | -------- | ----------------------------------------------- |
| version       | `v0.9.0` | The version of `typst`, alias for typst_version |
| typst_version | `défaut` | The current Typst version                       |
| symbole       |          | Reflète la valeur de l'option `symbol`          |
| style\*       |          | Reflète la valeur de l'option `style`           |

\*: Cette variable peut uniquement être utilisée dans une chaine de style
