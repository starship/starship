# V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### Opciones

| Opción              | Predeterminado                               | Descripción                                                                  |
| ------------------- | -------------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`         | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                                  | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'V '`                                       | Una cadena de formato que representa el símbolo de V                         |
| `detect_extensions` | `['v']`                                      | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                         | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'blue bold'`                                | El estilo del módulo.                                                        |
| `disabled`          | `false`                                      | Disables the `vlang` module.                                                 |

### Variables

| Variable | Ejemplo | Descripción                            |
| -------- | ------- | -------------------------------------- |
| version  | `v0.2`  | The version of `v`                     |
| symbol   |         | Refleja el valor de la opción `symbol` |
| style\*  |         | Refleja el valor de la opción `style`  |

### Ejemplo

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```
