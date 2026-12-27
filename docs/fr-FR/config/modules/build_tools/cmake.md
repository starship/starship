# CMake

The `cmake` module shows the currently installed version of [CMake](https://cmake.org/). Par défaut, le module s’activera si l’une de ces conditions est remplie:

- The current directory contains a `CMakeLists.txt` file
- The current directory contains a `CMakeCache.txt` file

### Options

| Option              | Défaut                                 | Description                                                                    |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`   | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                            | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'△ '`                                 | Le symbole utilisé avant la version de cmake.                                  |
| `detect_extensions` | `[]`                                   | Les extensions qui déclenchent ce module                                       |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | Quels fichiers devraient activer ce module                                     |
| `detect_folders`    | `[]`                                   | Quels dossiers devraient activer ce module                                     |
| `style`             | `'bold blue'`                          | Le style pour le module.                                                       |
| `disabled`          | `false`                                | Disables the `cmake` module.                                                   |

### Variables

| Variable | Exemple   | Description                            |
| -------- | --------- | -------------------------------------- |
| version  | `v3.17.3` | La version de cmake                    |
| symbole  |           | Reflète la valeur de l'option `symbol` |
| style\*  |           | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style
