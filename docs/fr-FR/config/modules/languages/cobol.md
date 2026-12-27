# COBOL / GNUCOBOL

The `cobol` module shows the currently installed version of COBOL.
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains any files ending in `.cob` or `.COB`
- The current directory contains any files ending in `.cbl` or `.CBL`

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `symbole`           | `'⚙️ '`                              | Le symbole utilisé avant d’afficher la version de COBOL.                       |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold blue'`                        | Le style pour le module.                                                       |
| `detect_extensions` | `['cbl', 'cob', 'CBL', 'COB']`       | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `[]`                                 | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `disabled`          | `false`                              | Disables the `cobol` module.                                                   |

### Variables

| Variable | Exemple    | Description                            |
| -------- | ---------- | -------------------------------------- |
| version  | `v3.1.2.0` | The version of `cobol`                 |
| symbole  |            | Reflète la valeur de l'option `symbol` |
| style\*  |            | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style
