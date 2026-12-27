# V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### Opsi

| Opsi                | Bawaan                                       | Deskripsi                                                                |
| ------------------- | -------------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`         | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                                  | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'V '`                                       | A format string representing the symbol of V                             |
| `detect_extensions` | `['v']`                                      | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                         | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'blue bold'`                                | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                      | Disables the `vlang` module.                                             |

### Variabel

| Variabel | Contoh | Deskripsi                        |
| -------- | ------ | -------------------------------- |
| version  | `v0.2` | The version of `v`               |
| symbol   |        | Menyalin nilai dari opsi `style` |
| style\*  |        | Menyalin nilai dari opsi `style` |

### Contoh

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```
