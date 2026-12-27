# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### Opciones

| Opción              | Predeterminado                           | Descripción                                                                  |
| ------------------- | ---------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                              | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `['.metals']`                            | Qué carpetas deberían activar este módulo.                                   |
| `simbol`            | `'🆂 '`                                  | Una cadena de formato que representa el símbolo de Scala.                    |
| `style`             | `'red bold'`                             | El estilo del módulo.                                                        |
| `disabled`          | `false`                                  | Disables the `scala` module.                                                 |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `2.13.5` | The version of `scala`                 |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
