# Swift

By default the `swift` module shows the currently installed version of [Swift](https://swift.org/).
El módulo se mostrará si se cumplen alguna de las siguientes condiciones:

- The current directory contains a `Package.swift` file
- The current directory contains a file with the `.swift` extension

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🐦 '`                              | Una cadena de formato que representa el símbolo de Swift                     |
| `detect_extensions` | `['swift']`                          | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['Package.swift']`                  | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold 202'`                         | El estilo del módulo.                                                        |
| `disabled`          | `false`                              | Disables the `swift` module.                                                 |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v5.2.4` | The version of `swift`                 |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[swift]
format = 'vía [🏎  $version](red bold)'
```
