# Crystal

The `crystal` module shows the currently installed version of [Crystal](https://crystal-lang.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `shard.yml` file
- The current directory contains a `.cr` file

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `simbol`            | `'🔮 '`                              | El símbolo usado antes de mostrar la versión del crystal.                    |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold red'`                         | El estilo del módulo.                                                        |
| `detect_extensions` | `['cr']`                             | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['shard.yml']`                      | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `disabled`          | `false`                              | Disables the `crystal` module.                                               |

### Variables

| Variable | Ejemplo   | Descripción                            |
| -------- | --------- | -------------------------------------- |
| version  | `v0.32.1` | The version of `crystal`               |
| symbol   |           | Refleja el valor de la opción `symbol` |
| style\*  |           | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[crystal]
format = 'via [✨ $version](bold blue) '
```
