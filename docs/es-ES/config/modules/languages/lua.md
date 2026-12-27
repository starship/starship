# Lua

The `lua` module shows the currently installed version of [Lua](http://www.lua.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `.lua-version` file
- The current directory contains a `lua` directory
- The current directory contains a file with the `.lua` extension

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🌙 '`                              | Una cadena de formato que representa el símbolo de Lua.                      |
| `detect_extensions` | `['lua']`                            | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['.lua-version']`                   | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `['lua']`                            | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold blue'`                        | El estilo del módulo.                                                        |
| `lua_binary`        | `'lua'`                              | Configura el binario lua que Starship ejecuta al obtener la versión.         |
| `disabled`          | `false`                              | Disables the `lua` module.                                                   |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v5.4.0` | The version of `lua`                   |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[lua]
format = 'via [🌕 $version](bold blue) '
```
