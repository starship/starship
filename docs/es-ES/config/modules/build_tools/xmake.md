# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). Por defecto el módulo se activará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `xmake.lua` file

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'△ '`                               | The symbol used before the version of xmake.                                 |
| `detect_extensions` | `[]`                                 | Qué extensiones deben activar este módulo                                    |
| `detect_files`      | `['xmake.lua']`                      | Qué nombres de archivo deben activar este módulo                             |
| `detect_folders`    | `[]`                                 | Qué carpetas deben activar este módulo                                       |
| `style`             | `'bold green'`                       | El estilo del módulo.                                                        |
| `disabled`          | `false`                              | Disables the `xmake` module.                                                 |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v2.9.5` | The version of xmake                   |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo
