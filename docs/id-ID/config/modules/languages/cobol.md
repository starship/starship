# COBOL / GNUCOBOL

The `cobol` module shows the currently installed version of COBOL.
By default, the module will be shown if any of the following conditions are met:

- The current directory contains any files ending in `.cob` or `.COB`
- The current directory contains any files ending in `.cbl` or `.CBL`

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                                                |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------ |
| `symbol`            | `'⚙️ '`                              | The symbol used before displaying the version of COBOL.                  |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold blue'`                        | Gaya penataan untuk modul.                                               |
| `detect_extensions` | `['cbl', 'cob', 'CBL', 'COB']`       | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `[]`                                 | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                 | Folder mana yang sebaiknya memicul modul ini.                            |
| `disabled`          | `false`                              | Disables the `cobol` module.                                             |

### Variabel

| Variabel | Contoh     | Deskripsi                        |
| -------- | ---------- | -------------------------------- |
| version  | `v3.1.2.0` | The version of `cobol`           |
| symbol   |            | Menyalin nilai dari opsi `style` |
| style\*  |            | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string
