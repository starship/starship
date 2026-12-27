# Mojo

The `mojo` module shows the current version of [Mojo programming language](https://www.modular.com/mojo) installed

### Opsi

| Opsi                | Bawaan                                | Deskripsi                                              |
| ------------------- | ------------------------------------- | ------------------------------------------------------ |
| `format`            | `'with [$symbol($version )]($style)'` | Format dari modul.                                     |
| `symbol`            | `'🔥 '`                               | The symbol used before displaying the version of Mojo. |
| `style`             | `'bold 208'`                          | Gaya penataan untuk modul.                             |
| `disabled`          | `false`                               | Disables the `mojo` module.                            |
| `detect_extensions` | `['mojo', '🔥']`                      | Ekstensi mana yang sebaiknya memicu modul ini.         |
| `detect_files`      | `[]`                                  | filenames mana yang sebaiknya memicu modul ini.        |
| `detect_folders`    | `[]`                                  | Folder mana yang sebaiknya memicul modul ini.          |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `24.4.0` | The version of `mojo`            |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[mojo]
format = 'via [mojo ($version )($hash )]($style)'
```
