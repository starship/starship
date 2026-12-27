# Elm

The `elm` module shows the currently installed version of [Elm](https://elm-lang.org/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori terkini yang berisikan sebuah file `elm.json`
- Direktori terkini yang berisikan sebuah file `elm-package.json`
- Direktori terkini yang berisikan sebuah file `elm-version`
- Direktori terkini yang berisikan sebuah folder`elm-stuff`
- The current directory contains `*.elm` files

### Opsi

| Opsi                | Bawaan                                             | Deskripsi                                                                |
| ------------------- | -------------------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`               | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                                        | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🌳 '`                                            | Sebuah format string yang melambangkan simbol Elm.                       |
| `detect_extensions` | `['elm']`                                          | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['elm.json', 'elm-package.json', '.elm-version']` | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `['elm-stuff']`                                    | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'cyan bold'`                                      | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                            | Menonaktifkan modul `elm`.                                               |

### Variabel

| Variabel | Contoh    | Deskripsi                        |
| -------- | --------- | -------------------------------- |
| version  | `v0.19.1` | Versi dari `elm`                 |
| symbol   |           | Menyalin nilai dari opsi `style` |
| style\*  |           | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[elm]
format = 'via [ $version](cyan bold) '
```
