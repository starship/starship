# Daml

The `daml` module shows the currently used [Daml](https://www.digitalasset.com/developers)
SDK version when you are in the root directory of your Daml project. The `sdk-version` in
the `daml.yaml` file will be used, unless it's overridden by the `DAML_SDK_VERSION`
environment variable.
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori ini memiliki berkas `daml.yaml`

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                                                |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'Λ '`                               | A format string representing the symbol of Daml                          |
| `style`             | `'bold cyan'`                        | Gaya penataan untuk modul.                                               |
| `detect_extensions` | `[]`                                 | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['daml.yaml']`                      | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                 | Folder mana yang sebaiknya memicul modul ini.                            |
| `disabled`          | `false`                              | Disables the `daml` module.                                              |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `v2.2.0` | The version of `daml`            |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[daml]
format = 'via [D $version](bold bright-green) '
```
