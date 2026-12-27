# Rust

By default the `rust` module shows the currently installed version of [Rust](https://www.rust-lang.org/).
The module will be shown if any of the following conditions are met:

- The current directory contains a `Cargo.toml` file
- The current directory contains a file with the `.rs` extension

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'🦀 '`                              | A format string representing the symbol of Rust                                   |
| `detect_extensions` | `['rs']`                             | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['Cargo.toml']`                     | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'bold red'`                         | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                              | Disables the `rust` module.                                                       |

### Variables

| Variable  | Esempio           | Descrizione                                  |
| --------- | ----------------- | -------------------------------------------- |
| version   | `v1.43.0-nightly` | The version of `rustc`                       |
| numver    | `1.51.0`          | The numeric component of the `rustc` version |
| toolchain | `beta`            | The toolchain version                        |
| symbol    |                   | Mirrors the value of option `symbol`         |
| style\*   |                   | Mirrors the value of option `style`          |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[rust]
format = 'via [⚙️ $version](red bold)'
```
