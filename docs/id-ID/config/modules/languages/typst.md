# Typst

The `typst` module shows the current installed version of Typst used in a project.

By default, the module will be shown if any of the following conditions are met:

- Direktori ini memiliki berkas `template.typ`
- The current directory contains any `*.typ` file

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                                                |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'t '`                               | A format string representing the symbol of Typst                         |
| `style`             | `'bold #0093A7'`                     | Gaya penataan untuk modul.                                               |
| `detect_extensions` | `['typ']`                            | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['template.typ']`                   | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                 | Folder mana yang sebaiknya memicul modul ini.                            |
| `disabled`          | `false`                              | Disables the `typst` module.                                             |

### Variabel

| Variabel      | Contoh   | Deskripsi                                       |
| ------------- | -------- | ----------------------------------------------- |
| version       | `v0.9.0` | The version of `typst`, alias for typst_version |
| typst_version | `bawaan` | The current Typst version                       |
| symbol        |          | Menyalin nilai dari opsi `style`                |
| style\*       |          | Menyalin nilai dari opsi `style`                |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string
