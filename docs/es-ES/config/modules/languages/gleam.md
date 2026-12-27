# Gleam

The `gleam` module shows the currently installed version of [Gleam](https://gleam.run/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `gleam.toml` file
- The current directory contains a file with the `.gleam` extension

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'⭐ '`                               | A format string representing the symbol of Gleam.                            |
| `detect_extensions` | `['gleam']`                          | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['gleam.toml']`                     | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold #FFAFF3'`                     | El estilo del módulo.                                                        |
| `disabled`          | `false`                              | Disables the `gleam` module.                                                 |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v1.0.0` | The version of `gleam`                 |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[gleam]
format = 'via [⭐ $version](bold red) '
```
