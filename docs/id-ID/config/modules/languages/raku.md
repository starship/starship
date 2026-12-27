# Raku

The `raku` module shows the currently installed version of [Raku](https://www.raku.org/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- The current directory contains a `META6.json` file
- The current directory contains a `.p6`, `.pm6`, `.raku`, `.rakumod` or `.pod6`

### Opsi

| Opsi                | Bawaan                                           | Deskripsi                                                                |
| ------------------- | ------------------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version-$vm_version )]($style)'` | The format string for the module.                                        |
| `version_format`    | `'${raw}'`                                       | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🦋 '`                                          | The symbol used before displaying the version of Raku                    |
| `detect_extensions` | `['p6', 'pm6', 'pod6', 'raku', 'rakumod']`       | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['META6.json']`                                 | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                             | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold 149'`                                     | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                          | Disables the `raku` module.                                              |

### Variabel

| Variabel   | Contoh | Deskripsi                            |
| ---------- | ------ | ------------------------------------ |
| version    | `v6.d` | The version of `raku`                |
| vm_version | `moar` | The version of VM `raku` is built on |
| symbol     |        | Menyalin nilai dari opsi `style`     |
| style\*    |        | Menyalin nilai dari opsi `style`     |

### Contoh

```toml
# ~/.config/starship.toml

[raku]
format = 'via [🦪 $version]($style) '
```
