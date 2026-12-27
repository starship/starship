# Rust

By default the `rust` module shows the currently installed version of [Rust](https://www.rust-lang.org/).
Le module sera affiché si l'une de ces conditions est remplie:

- The current directory contains a `Cargo.toml` file
- The current directory contains a file with the `.rs` extension

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🦀 '`                              | Une chaîne de caractères représentant le symbole de Rust                       |
| `detect_extensions` | `['rs']`                             | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['Cargo.toml']`                     | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold red'`                         | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `rust` module.                                                    |

### Variables

| Variable  | Exemple           | Description                                  |
| --------- | ----------------- | -------------------------------------------- |
| version   | `v1.43.0-nightly` | The version of `rustc`                       |
| numver    | `1.51.0`          | The numeric component of the `rustc` version |
| toolchain | `beta`            | The toolchain version                        |
| symbole   |                   | Reflète la valeur de l'option `symbol`       |
| style\*   |                   | Reflète la valeur de l'option `style`        |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[rust]
format = 'via [⚙️ $version](red bold)'
```
