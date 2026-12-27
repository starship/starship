# Quarto

The `quarto` module shows the current installed version of Quarto used in a project.

Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `_quarto.yml` file
- The current directory contains any `*.qmd` file

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'⨁ '`                               | A format string representing the symbol of Quarto                            |
| `style`             | `'bold #75AADB'`                     | El estilo del módulo.                                                        |
| `detect_extensions` | `['qmd']`                            | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['_quarto.yml']`                    | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `disabled`          | `false`                              | Disables the `quarto` module.                                                |

### Variables

| Variable | Ejemplo   | Descripción                            |
| -------- | --------- | -------------------------------------- |
| version  | `1.4.549` | The version of `quarto`                |
| symbol   |           | Refleja el valor de la opción `symbol` |
| style\*  |           | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo
