# Fortran

The `fortran` module shows the current compiler version of Fortran.

### Options

| Option              | Défaut                                                                                                                      | Description                                                                    |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `symbole`           | `'🅵  '`                                                                                                                    | The symbol used before displaying the version of Fortran.                      |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                                                                | Format du module.                                                              |
| `version_format`    | `'${raw}'`                                                                                                                  | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold purple'`                                                                                                             | Le style pour le module.                                                       |
| `detect_extensions` | `['f', 'F', 'for', 'FOR', 'ftn', 'FTN', 'f77', 'F77', 'f90', 'F90', 'f95', 'F95','f03', 'F03', 'f08', 'F08', 'f18', 'F18']` | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['fpm.toml']`                                                                                                              | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                                                                                                        | Les dossiers qui activent ce module.                                           |
| `commandes`         | `[ [ 'gfortran', '--version' ], [ 'flang', '--version' ], [ 'flang-new', '--version' ] ]`                                   | Comment détecter quel est le compilateur                                       |
| `disabled`          | `false`                                                                                                                     | Disables the `fortran` module.                                                 |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| name     | gfortran | Le nom du compilateur                  |
| version  | `14.2.0` | The version of the Fortran compiler    |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Commandes

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['myfortran', '--version']`. Starship essayera d'exécuter chaque commande jusqu'à obtenir un résultat sur STDOUT.

If a Fortran compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/).
