# PureScript

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `spago.dhall` file
- The current directory contains a `spago.yaml` file
- The current directory contains a `spago.lock` file
- The current directory contains a file with the `.purs` extension

### Opciones

| Opción              | Predeterminado                                | Descripción                                                                  |
| ------------------- | --------------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`          | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                                   | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'<=> '`                                      | El símbolo usado antes de mostrar la versión de PureScript.                  |
| `detect_extensions` | `['purs']`                                    | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                          | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold white'`                                | El estilo del módulo.                                                        |
| `disabled`          | `false`                                       | Disables the `purescript` module.                                            |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `0.13.5` | The version of `purescript`            |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```
