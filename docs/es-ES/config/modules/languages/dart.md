# Dart

The `dart` module shows the currently installed version of [Dart](https://dart.dev/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a file with `.dart` extension
- The current directory contains a `.dart_tool` directory
- The current directory contains a `pubspec.yaml`, `pubspec.yml` or `pubspec.lock` file

### Opciones

| Opción              | Predeterminado                                    | Descripción                                                                  |
| ------------------- | ------------------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`              | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                                       | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🎯 '`                                           | Una cadena de formato que representa el símbolo de Dart                      |
| `detect_extensions` | `['dart']`                                        | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['pubspec.yaml', 'pubspec.yml', 'pubspec.lock']` | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `['.dart_tool']`                                  | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold blue'`                                     | El estilo del módulo.                                                        |
| `disabled`          | `false`                                           | Disables the `dart` module.                                                  |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v2.8.4` | The version of `dart`                  |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[dart]
format = 'via [🔰 $version](bold red) '
```
