# Perl

The `perl` module shows the currently installed version of [Perl](https://www.perl.org/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- The current directory contains a `Makefile.PL` or `Build.PL` file
- The current directory contains a `cpanfile` or `cpanfile.snapshot` file
- The current directory contains a `META.json` file or `META.yml` file
- The current directory contains a `.perl-version` file
- The current directory contains a `.pl`, `.pm` or `.pod`

### Opsi

| Opsi                | Bawaan                                                                                                   | Deskripsi                                                                |
| ------------------- | -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`                                                                     | The format string for the module.                                        |
| `version_format`    | `'v${raw}'`                                                                                              | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🐪 '`                                                                                                  | The symbol used before displaying the version of Perl                    |
| `detect_extensions` | `['pl', 'pm', 'pod']`                                                                                    | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['Makefile.PL', 'Build.PL', 'cpanfile', 'cpanfile.snapshot', 'META.json', 'META.yml', '.perl-version']` | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                                                                                     | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold 149'`                                                                                             | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                                                                                  | Disables the `perl` module.                                              |

### Variabel

| Variabel | Contoh    | Deskripsi                        |
| -------- | --------- | -------------------------------- |
| version  | `v5.26.1` | The version of `perl`            |
| symbol   |           | Menyalin nilai dari opsi `style` |
| style\*  |           | Menyalin nilai dari opsi `style` |

### Contoh

```toml
# ~/.config/starship.toml

[perl]
format = 'via [🦪 $version]($style) '
```
