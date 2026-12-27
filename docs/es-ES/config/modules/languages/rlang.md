# R

The `rlang` module shows the currently installed version of [R](https://www.r-project.org/). El módulo se mostrará si
se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a file with the `.R` extension.
- The current directory contains a file with the `.Rd` extension.
- The current directory contains a file with the `.Rmd` extension.
- The current directory contains a file with the `.Rproj` extension.
- The current directory contains a file with the `.Rsx` extension.
- The current directory contains a `DESCRIPTION` file
- The current directory contains a `.Rproj.user` folder

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'📐'`                               | Una cadena de formato que representa el símbolo de R.                        |
| `style`             | `'blue bold'`                        | El estilo del módulo.                                                        |
| `detect_extensions` | `['R', 'Rd', 'Rmd', 'Rproj', 'Rsx']` | Qué extensiones deben activar este módulo                                    |
| `detect_files`      | `['DESCRIPTION']`                    | Qué nombres de archivo deben activar este módulo                             |
| `detect_folders`    | `['.Rproj.user']`                    | Qué carpetas deben activar este módulo                                       |
| `disabled`          | `false`                              | Disables the `r` module.                                                     |

### Variables

| Variable | Ejemplo       | Descripción                            |
| -------- | ------------- | -------------------------------------- |
| version  | `v4.0.5`      | The version of `R`                     |
| symbol   |               | Refleja el valor de la opción `symbol` |
| style    | `'blue bold'` | Refleja el valor de la opción `style`  |

### Ejemplo

```toml
# ~/.config/starship.toml

[rlang]
format = 'with [📐 $version](blue bold) '
```
