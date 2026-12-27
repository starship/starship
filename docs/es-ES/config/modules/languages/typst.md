# Typst

The `typst` module shows the current installed version of Typst used in a project.

Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `template.typ` file
- The current directory contains any `*.typ` file

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'t '`                               | A format string representing the symbol of Typst                             |
| `style`             | `'bold #0093A7'`                     | El estilo del módulo.                                                        |
| `detect_extensions` | `['typ']`                            | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['template.typ']`                   | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `disabled`          | `false`                              | Disables the `typst` module.                                                 |

### Variables

| Variable      | Ejemplo          | Descripción                                     |
| ------------- | ---------------- | ----------------------------------------------- |
| version       | `v0.9.0`         | The version of `typst`, alias for typst_version |
| typst_version | `predeterminado` | The current Typst version                       |
| symbol        |                  | Refleja el valor de la opción `symbol`          |
| style\*       |                  | Refleja el valor de la opción `style`           |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo
