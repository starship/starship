# Buf

The `buf` module shows the currently installed version of [Buf](https://buf.build). By default, the module is shown if the current directory contains a [`buf.yaml`](https://docs.buf.build/configuration/v1/buf-yaml), [`buf.gen.yaml`](https://docs.buf.build/configuration/v1/buf-gen-yaml), or [`buf.work.yaml`](https://docs.buf.build/configuration/v1/buf-work-yaml) configuration file.

### Opsi

| Opsi                | Bawaan                                          | Deskripsi                                             |
| ------------------- | ----------------------------------------------- | ----------------------------------------------------- |
| `format`            | `'with [$symbol($version )]($style)'`           | The format for the `buf` module.                      |
| `version_format`    | `'v${raw}'`                                     | Format dari versi.                                    |
| `symbol`            | `'🐃 '`                                         | The symbol used before displaying the version of Buf. |
| `detect_extensions` | `[]`                                            | Ekstensi mana yang sebaiknya memicu modul ini.        |
| `detect_files`      | `['buf.yaml', 'buf.gen.yaml', 'buf.work.yaml']` | filenames mana yang sebaiknya memicu modul ini.       |
| `detect_folders`    | `[]`                                            | Folder mana yang sebaiknya memicul modul ini.         |
| `style`             | `'bold blue'`                                   | Gaya penataan untuk modul.                            |
| `disabled`          | `false`                                         | Menonaktifkan modul `elixir`.                         |

### Variabel

| Variabel  | Contoh   | Deskripsi                        |
| --------- | -------- | -------------------------------- |
| `version` | `v1.0.0` | The version of `buf`             |
| `symbol`  |          | Menyalin nilai dari opsi `style` |
| `style`\* |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[buf]
symbol = '🦬 '
```
