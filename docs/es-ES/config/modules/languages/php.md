# PHP

The `php` module shows the currently installed version of [PHP](https://www.php.net/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `composer.json` file
- The current directory contains a `.php-version` file
- The current directory contains a `.php` extension

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🐘 '`                              | El símbolo usado antes de mostrar la versión de PHP.                         |
| `detect_extensions` | `['php']`                            | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['composer.json', '.php-version']`  | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'147 bold'`                         | El estilo del módulo.                                                        |
| `disabled`          | `false`                              | Disables the `php` module.                                                   |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v7.3.8` | The version of `php`                   |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[php]
format = 'via [🔹 $version](147 bold) '
```
