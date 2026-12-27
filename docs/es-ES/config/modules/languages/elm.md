# Elm

The `elm` module shows the currently installed version of [Elm](https://elm-lang.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `elm.json` file
- The current directory contains a `elm-package.json` file
- The current directory contains a `.elm-version` file
- The current directory contains a `elm-stuff` folder
- The current directory contains `*.elm` files

### Opciones

| Opción              | Predeterminado                                     | Descripción                                                                  |
| ------------------- | -------------------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`               | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                                        | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🌳 '`                                            | Una cadena de formato que representa el símbolo de Elm.                      |
| `detect_extensions` | `['elm']`                                          | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['elm.json', 'elm-package.json', '.elm-version']` | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `['elm-stuff']`                                    | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'cyan bold'`                                      | El estilo del módulo.                                                        |
| `disabled`          | `false`                                            | Disables the `elm` module.                                                   |

### Variables

| Variable | Ejemplo   | Descripción                            |
| -------- | --------- | -------------------------------------- |
| version  | `v0.19.1` | The version of `elm`                   |
| symbol   |           | Refleja el valor de la opción `symbol` |
| style\*  |           | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[elm]
format = 'via [ $version](cyan bold) '
```
