# Bun

The `bun` module shows the currently installed version of the [bun](https://bun.sh) JavaScript runtime.
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `bun.lock` file
- The current directory contains a `bun.lockb` file
- The current directory contains a `bunfig.toml` file

### Opciones

| Opción              | Predeterminado                             | Descripción                                                                  |
| ------------------- | ------------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`       | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                                | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🥟 '`                                    | A format string representing the symbol of Bun.                              |
| `detect_extensions` | `[]`                                       | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                       | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold red'`                               | El estilo del módulo.                                                        |
| `disabled`          | `false`                                    | Disables the `bun` module.                                                   |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v0.1.4` | The version of `bun`                   |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

#### Customize the format

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```
