# Bun

The `bun` module shows the currently installed version of the [bun](https://bun.sh) JavaScript runtime.
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori ini memiliki berkas `bun.lock`
- Direktori ini memiliki berkas `bun.lockb`
- Direktori ini memiliki berkas `bunfig.toml`

### Opsi

| Opsi                | Bawaan                                     | Deskripsi                                                                |
| ------------------- | ------------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`       | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                                | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🥟 '`                                    | A format string representing the symbol of Bun.                          |
| `detect_extensions` | `[]`                                       | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                       | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold red'`                               | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                    | Disables the `bun` module.                                               |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `v0.1.4` | The version of `bun`             |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

#### Customize the format

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```
