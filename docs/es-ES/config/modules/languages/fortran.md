# Fortran

The `fortran` module shows the current compiler version of Fortran.

### Opciones

| Opción              | Predeterminado                                                                                                              | Descripción                                                                  |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `simbol`            | `'🅵  '`                                                                                                                    | The symbol used before displaying the version of Fortran.                    |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                                                                | El formato del módulo.                                                       |
| `version_format`    | `'${raw}'`                                                                                                                  | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold purple'`                                                                                                             | El estilo del módulo.                                                        |
| `detect_extensions` | `['f', 'F', 'for', 'FOR', 'ftn', 'FTN', 'f77', 'F77', 'f90', 'F90', 'f95', 'F95','f03', 'F03', 'f08', 'F08', 'f18', 'F18']` | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['fpm.toml']`                                                                                                              | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                                                                                                        | Qué carpetas deberían activar este módulo.                                   |
| `commands`          | `[ [ 'gfortran', '--version' ], [ 'flang', '--version' ], [ 'flang-new', '--version' ] ]`                                   | Cómo detectar cuál compilador es                                             |
| `disabled`          | `false`                                                                                                                     | Disables the `fortran` module.                                               |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| name     | gfortran | El nombre del compilador               |
| version  | `14.2.0` | The version of the Fortran compiler    |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['myfortran', '--version']`. Starship intentará ejecutar cada comando hasta que obtenga un resultado en STDOUT.

If a Fortran compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/).
