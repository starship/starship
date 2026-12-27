# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori ini memiliki berkas `xmake.lua`

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                                                |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'△ '`                               | The symbol used before the version of xmake.                             |
| `detect_extensions` | `[]`                                 | Ekstensi mana yang sebaiknya memicu modul ini                            |
| `detect_files`      | `['xmake.lua']`                      | filenames mana yang sebaiknya memicu modul ini                           |
| `detect_folders`    | `[]`                                 | Folder mana yang sebaiknya memicul modul ini                             |
| `style`             | `'bold green'`                       | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                              | Disables the `xmake` module.                                             |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `v2.9.5` | The version of xmake             |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string
