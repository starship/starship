# OCaml

The `ocaml` module shows the currently installed version of [OCaml](https://ocaml.org/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- The current directory contains a file with `.opam` extension or `_opam` directory
- The current directory contains a `esy.lock` directory
- The current directory contains a `dune` or `dune-project` file
- The current directory contains a `jbuild` or `jbuild-ignore` file
- The current directory contains a `.merlin` file
- The current directory contains a file with `.ml`, `.mli`, `.re` or `.rei` extension

### Opsi

| Opsi                      | Bawaan                                                                   | Deskripsi                                                                |
| ------------------------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------ |
| `format`                  | `'via [$symbol($version )(\($switch_indicator$switch_name\) )]($style)'` | The format string for the module.                                        |
| `version_format`          | `'v${raw}'`                                                              | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`                  | `'🐫 '`                                                                  | The symbol used before displaying the version of OCaml.                  |
| `global_switch_indicator` | `''`                                                                     | The format string used to represent global OPAM switch.                  |
| `local_switch_indicator`  | `'*'`                                                                    | The format string used to represent local OPAM switch.                   |
| `detect_extensions`       | `['opam', 'ml', 'mli', 're', 'rei']`                                     | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`            | `['dune', 'dune-project', 'jbuild', 'jbuild-ignore', '.merlin']`         | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`          | `['_opam', 'esy.lock']`                                                  | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`                   | `'bold yellow'`                                                          | Gaya penataan untuk modul.                                               |
| `disabled`                | `false`                                                                  | Disables the `ocaml` module.                                             |

### Variabel

| Variabel         | Contoh       | Deskripsi                                                                                |
| ---------------- | ------------ | ---------------------------------------------------------------------------------------- |
| version          | `v4.10.0`    | The version of `ocaml`                                                                   |
| switch_name      | `my-project` | The active OPAM switch                                                                   |
| switch_indicator |              | Mirrors `global_switch_indicator` or `local_switch_indicator` for the active OPAM switch |
| symbol           |              | Menyalin nilai dari opsi `style`                                                         |
| style\*          |              | Menyalin nilai dari opsi `style`                                                         |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[ocaml]
format = 'via [🐪 $version]($style) '
```
