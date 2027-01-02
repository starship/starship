# CPP

The `cpp` module shows some information about your `C++` compiler. When enabled,
the module will be shown if the current directory contains a `.cpp`, `.hpp`, or other `C++`-related files.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opciones

| Opción              | Predeterminado                                                                   | Descripción                                                                  |
| ------------------- | -------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                     | La cadena de formato para el módulo.                                         |
| `version_format`    | `'v${raw}'`                                                                      | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'C++ '`                                                                         | El símbolo usado antes de mostrar los detalles del compilador                |
| `detect_extensions` | `['cpp', 'cc', 'cxx', 'c++', 'hpp', 'hh', 'hxx', 'h++', 'tcc']`                  | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `[]`                                                                             | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                                                             | Qué carpetas deberían activar este módulo.                                   |
| `commands`          | `[ [ 'c++', '--version' ], [ 'g++', '--version' ], [ 'clang++', '--version' ] ]` | Cómo detectar cuál compilador es                                             |
| `style`             | `'bold 149'`                                                                     | El estilo del módulo.                                                        |
| `disabled`          | `true`                                                                           | Disables the `cpp` module.                                                   |

### Variables

| Variable | Ejemplo | Descripción                            |
| -------- | ------- | -------------------------------------- |
| name     | clang++ | El nombre del compilador               |
| version  | 13.0.0  | La versión del compilador              |
| symbol   |         | Refleja el valor de la opción `symbol` |
| style    |         | Refleja el valor de la opción `style`  |

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycpp', '--version']`. Starship intentará ejecutar cada comando hasta que obtenga un resultado en STDOUT.

If a C++ compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### Ejemplo

```toml
# ~/.config/starship.toml

[cpp]
disabled = false
format = 'via [$name $version]($style)'
```
