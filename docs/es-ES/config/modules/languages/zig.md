# Zig

By default the `zig` module shows the currently installed version of [Zig](https://ziglang.org/).
El módulo se mostrará si se cumplen alguna de las siguientes condiciones:

- The current directory contains a `.zig` file

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'↯ '`                               | El símbolo usado antes de mostrar la versión de Zig.                         |
| `style`             | `'bold yellow'`                      | El estilo del módulo.                                                        |
| `disabled`          | `false`                              | Disables the `zig` module.                                                   |
| `detect_extensions` | `['zig']`                            | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `[]`                                 | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v0.6.0` | The version of `zig`                   |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[zig]
symbol = '⚡️ '
```
