# CMake

The `cmake` module shows the currently installed version of [CMake](https://cmake.org/). Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori terkini yang berisikan sebuah file `CMakeLists.txt`
- Direktori terkini yang berisikan sebuah file `CMakeCache.txt`

### Opsi

| Opsi                | Bawaan                                 | Deskripsi                                                                |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`   | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                            | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'△ '`                                 | Simbol yang digunakan sebelum versi cmake.                               |
| `detect_extensions` | `[]`                                   | Ekstensi mana yang sebaiknya memicu modul ini                            |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | filenames mana yang sebaiknya memicu modul ini                           |
| `detect_folders`    | `[]`                                   | Folder mana yang sebaiknya memicul modul ini                             |
| `style`             | `'bold blue'`                          | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                | Menonaktifkan modul `cmake`.                                             |

### Variabel

| Variabel | Contoh    | Deskripsi                        |
| -------- | --------- | -------------------------------- |
| version  | `v3.17.3` | Versi dari cmake                 |
| symbol   |           | Menyalin nilai dari opsi `style` |
| style\*  |           | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string
