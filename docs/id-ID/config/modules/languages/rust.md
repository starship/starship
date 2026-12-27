# Rust

By default the `rust` module shows the currently installed version of [Rust](https://www.rust-lang.org/).
The module will be shown if any of the following conditions are met:

- The current directory contains a `Cargo.toml` file
- The current directory contains a file with the `.rs` extension

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                                                |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🦀 '`                              | A format string representing the symbol of Rust                          |
| `detect_extensions` | `['rs']`                             | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['Cargo.toml']`                     | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                 | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold red'`                         | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                              | Disables the `rust` module.                                              |

### Variabel

| Variabel  | Contoh            | Deskripsi                                    |
| --------- | ----------------- | -------------------------------------------- |
| version   | `v1.43.0-nightly` | The version of `rustc`                       |
| numver    | `1.51.0`          | The numeric component of the `rustc` version |
| toolchain | `beta`            | The toolchain version                        |
| symbol    |                   | Menyalin nilai dari opsi `style`             |
| style\*   |                   | Menyalin nilai dari opsi `style`             |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[rust]
format = 'via [⚙️ $version](red bold)'
```
