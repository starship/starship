# Odin

The `odin` module shows the currently installed version of [Odin](https://odin-lang.org/). By default the module will be shown if the current directory contains a `.odin` file.

### Opciones

| Opción              | Predeterminado                       | Descripción                                            |
| ------------------- | ------------------------------------ | ------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                 |
| `show_commit`       | `false`                              | Shows the commit as part of the version.               |
| `simbol`            | `'Ø '`                               | The symbol used before displaying the version of Odin. |
| `style`             | `'bold bright-blue'`                 | El estilo del módulo.                                  |
| `disabled`          | `false`                              | Disables the `odin` module.                            |
| `detect_extensions` | `['odin']`                           | Qué extensiones deberían activar este módulo.          |
| `detect_files`      | `[]`                                 | Qué nombres de archivo deberían activar este módulo.   |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.             |

### Variables

| Variable | Ejemplo       | Descripción                            |
| -------- | ------------- | -------------------------------------- |
| version  | `dev-2024-03` | The version of `odin`                  |
| symbol   |               | Refleja el valor de la opción `symbol` |
| style\*  |               | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[odin]
format = 'via [󰹩 ($version )]($style)'
show_commit = true
```
