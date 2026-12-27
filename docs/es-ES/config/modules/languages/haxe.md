# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### Opciones

| Opción              | Predeterminado                                 | Descripción                                                                  |
| ------------------- | ---------------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`           | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                                    | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | Qué carpetas deberían activar este módulo.                                   |
| `simbol`            | `'⌘ '`                                         | A format string representing the symbol of Haxe.                             |
| `style`             | `'bold fg:202'`                                | El estilo del módulo.                                                        |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                                  |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v4.2.5` | The version of `haxe`                  |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
