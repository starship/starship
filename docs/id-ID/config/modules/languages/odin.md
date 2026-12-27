# Odin

The `odin` module shows the currently installed version of [Odin](https://odin-lang.org/). By default the module will be shown if the current directory contains a `.odin` file.

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                              |
| ------------------- | ------------------------------------ | ------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul.                                     |
| `show_commit`       | `false`                              | Shows the commit as part of the version.               |
| `symbol`            | `'Ø '`                               | The symbol used before displaying the version of Odin. |
| `style`             | `'bold bright-blue'`                 | Gaya penataan untuk modul.                             |
| `disabled`          | `false`                              | Disables the `odin` module.                            |
| `detect_extensions` | `['odin']`                           | Ekstensi mana yang sebaiknya memicu modul ini.         |
| `detect_files`      | `[]`                                 | filenames mana yang sebaiknya memicu modul ini.        |
| `detect_folders`    | `[]`                                 | Folder mana yang sebaiknya memicul modul ini.          |

### Variabel

| Variabel | Contoh        | Deskripsi                        |
| -------- | ------------- | -------------------------------- |
| version  | `dev-2024-03` | The version of `odin`            |
| symbol   |               | Menyalin nilai dari opsi `style` |
| style\*  |               | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[odin]
format = 'via [󰹩 ($version )]($style)'
show_commit = true
```
