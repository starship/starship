# PureScript

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori ini memiliki berkas `spago.dhall`
- Direktori ini memiliki berkas `spago.yaml`
- Direktori ini memiliki berkas `spago.lock`
- The current directory contains a file with the `.purs` extension

### Opsi

| Opsi                | Bawaan                                        | Deskripsi                                                                |
| ------------------- | --------------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`          | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                                   | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'<=> '`                                      | The symbol used before displaying the version of PureScript.             |
| `detect_extensions` | `['purs']`                                    | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                          | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold white'`                                | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                       | Disables the `purescript` module.                                        |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `0.13.5` | The version of `purescript`      |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```
