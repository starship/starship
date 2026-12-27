# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### Opsi

| Opsi                | Bawaan                                   | Deskripsi                                                                |
| ------------------- | ---------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [${symbol}(${version} )]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                              | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `['.metals']`                            | Folder mana yang sebaiknya memicul modul ini.                            |
| `symbol`            | `'🆂 '`                                  | A format string representing the symbol of Scala.                        |
| `style`             | `'red bold'`                             | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                  | Disables the `scala` module.                                             |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `2.13.5` | The version of `scala`           |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
