# CMake

The `cmake` module shows the currently installed version of [CMake](https://cmake.org/). Por defecto el módulo se activará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `CMakeLists.txt` file
- The current directory contains a `CMakeCache.txt` file

### Opciones

| Opción              | Predeterminado                         | Descripción                                                                  |
| ------------------- | -------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`   | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                            | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'△ '`                                 | El símbolo usado antes de la versión de cmake.                               |
| `detect_extensions` | `[]`                                   | Qué extensiones deben activar este módulo                                    |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | Qué nombres de archivo deben activar este módulo                             |
| `detect_folders`    | `[]`                                   | Qué carpetas deben activar este módulo                                       |
| `style`             | `'bold blue'`                          | El estilo del módulo.                                                        |
| `disabled`          | `false`                                | Disables the `cmake` module.                                                 |

### Variables

| Variable | Ejemplo   | Descripción                            |
| -------- | --------- | -------------------------------------- |
| version  | `v3.17.3` | La versión de cmake                    |
| symbol   |           | Refleja el valor de la opción `symbol` |
| style\*  |           | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo
