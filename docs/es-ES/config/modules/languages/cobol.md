# COBOL / GNUCOBOL

The `cobol` module shows the currently installed version of COBOL.
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains any files ending in `.cob` or `.COB`
- The current directory contains any files ending in `.cbl` or `.CBL`

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `simbol`            | `'⚙️ '`                              | El símbolo usado antes de mostrar la versión de COBOL.                       |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold blue'`                        | El estilo del módulo.                                                        |
| `detect_extensions` | `['cbl', 'cob', 'CBL', 'COB']`       | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `[]`                                 | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `disabled`          | `false`                              | Disables the `cobol` module.                                                 |

### Variables

| Variable | Ejemplo    | Descripción                            |
| -------- | ---------- | -------------------------------------- |
| version  | `v3.1.2.0` | The version of `cobol`                 |
| symbol   |            | Refleja el valor de la opción `symbol` |
| style\*  |            | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo
