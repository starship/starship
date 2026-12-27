# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). Par défaut, le module s’activera si l’une de ces conditions est remplie:

- The current directory contains a `xmake.lua` file

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'△ '`                               | The symbol used before the version of xmake.                                   |
| `detect_extensions` | `[]`                                 | Les extensions qui déclenchent ce module                                       |
| `detect_files`      | `['xmake.lua']`                      | Quels fichiers devraient activer ce module                                     |
| `detect_folders`    | `[]`                                 | Quels dossiers devraient activer ce module                                     |
| `style`             | `'bold green'`                       | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `xmake` module.                                                   |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v2.9.5` | The version of xmake                   |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style
