# Vagrant

The `vagrant` module shows the currently installed version of [Vagrant](https://www.vagrantup.com/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `Vagrantfile` file

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'⍱ '`                               | Una cadena de formato que representa el símbolo de Vagrant.                  |
| `detect_extensions` | `[]`                                 | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['Vagrantfile']`                    | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'cyan bold'`                        | El estilo del módulo.                                                        |
| `disabled`          | `false`                              | Disables the `vagrant` module.                                               |

### Variables

| Variable | Ejemplo          | Descripción                            |
| -------- | ---------------- | -------------------------------------- |
| version  | `Vagrant 2.2.10` | The version of `Vagrant`               |
| symbol   |                  | Refleja el valor de la opción `symbol` |
| style\*  |                  | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[vagrant]
format = 'via [⍱ $version](bold white) '
```
