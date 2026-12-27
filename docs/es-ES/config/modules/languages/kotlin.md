# Kotlin

The `kotlin` module shows the currently installed version of [Kotlin](https://kotlinlang.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `.kt` or a `.kts` file

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['kt', 'kts']`                      | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `[]`                                 | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `simbol`            | `'🅺 '`                              | Una cadena de formato que representa el símbolo de Kotlin.                   |
| `style`             | `'bold blue'`                        | El estilo del módulo.                                                        |
| `kotlin_binary`     | `'kotlin'`                           | Configura el binario kotlin que Starship ejecuta al obtener la versión.      |
| `disabled`          | `false`                              | Disables the `kotlin` module.                                                |

### Variables

| Variable | Ejemplo   | Descripción                            |
| -------- | --------- | -------------------------------------- |
| version  | `v1.4.21` | The version of `kotlin`                |
| symbol   |           | Refleja el valor de la opción `symbol` |
| style\*  |           | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[kotlin]
symbol = '🅺 '
```

```toml
# ~/.config/starship.toml

[kotlin]
# Utiliza el compilador binario Kotlink para obtener la versión instalada
kotlin_binary = 'kotlinc'
```
