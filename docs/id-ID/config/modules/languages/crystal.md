# Crystal

The `crystal` module shows the currently installed version of [Crystal](https://crystal-lang.org/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori terkini yang berisikan sebuah file `shard.yml`
- Direktori terkini yang berisikan sebuah file `.cr`

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                                                |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------ |
| `symbol`            | `'🔮 '`                              | Simbol yang digunakan sebelum menampilkan versi crystal terkini.         |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold red'`                         | Gaya penataan untuk modul.                                               |
| `detect_extensions` | `['cr']`                             | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['shard.yml']`                      | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                 | Folder mana yang sebaiknya memicul modul ini.                            |
| `disabled`          | `false`                              | Menonaktifkan modul `crystal`.                                           |

### Variabel

| Variabel | Contoh    | Deskripsi                        |
| -------- | --------- | -------------------------------- |
| version  | `v0.32.1` | Versi dari `crystal`             |
| symbol   |           | Menyalin nilai dari opsi `style` |
| style\*  |           | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[crystal]
format = 'via [✨ $version](bold blue) '
```
