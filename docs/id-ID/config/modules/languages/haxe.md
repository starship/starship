# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### Opsi

| Opsi                | Bawaan                                         | Deskripsi                                                                |
| ------------------- | ---------------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`           | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                                    | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | Folder mana yang sebaiknya memicul modul ini.                            |
| `symbol`            | `'⌘ '`                                         | A format string representing the symbol of Haxe.                         |
| `style`             | `'bold fg:202'`                                | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                              |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `v4.2.5` | The version of `haxe`            |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
