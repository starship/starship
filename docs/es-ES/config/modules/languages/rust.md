# Rust

By default the `rust` module shows the currently installed version of [Rust](https://www.rust-lang.org/).
El módulo se mostrará si se cumplen alguna de las siguientes condiciones:

- The current directory contains a `Cargo.toml` file
- The current directory contains a file with the `.rs` extension

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🦀 '`                              | Una cadena de formato que representa el símbolo de Rust                      |
| `detect_extensions` | `['rs']`                             | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['Cargo.toml']`                     | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold red'`                         | El estilo del módulo.                                                        |
| `disabled`          | `false`                              | Disables the `rust` module.                                                  |

### Variables

| Variable  | Ejemplo           | Descripción                                  |
| --------- | ----------------- | -------------------------------------------- |
| version   | `v1.43.0-nightly` | The version of `rustc`                       |
| numver    | `1.51.0`          | The numeric component of the `rustc` version |
| toolchain | `beta`            | La versión de toolchain                      |
| symbol    |                   | Refleja el valor de la opción `symbol`       |
| style\*   |                   | Refleja el valor de la opción `style`        |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[rust]
format = 'via [⚙️ $version](red bold)'
```
