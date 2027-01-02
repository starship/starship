# R

The `rlang` module shows the currently installed version of [R](https://www.r-project.org/). The module will be shown if
any of the following conditions are met:

- The current directory contains a file with the `.R` extension.
- The current directory contains a file with the `.Rd` extension.
- The current directory contains a file with the `.Rmd` extension.
- The current directory contains a file with the `.Rproj` extension.
- The current directory contains a file with the `.Rsx` extension.
- The current directory contains a `DESCRIPTION` file
- The current directory contains a `.Rproj.user` folder

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                                                |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'📐 '`                              | A format string representing the symbol of R.                            |
| `style`             | `'blue bold'`                        | Gaya penataan untuk modul.                                               |
| `detect_extensions` | `['R', 'Rd', 'Rmd', 'Rproj', 'Rsx']` | Ekstensi mana yang sebaiknya memicu modul ini                            |
| `detect_files`      | `['DESCRIPTION']`                    | filenames mana yang sebaiknya memicu modul ini                           |
| `detect_folders`    | `['.Rproj.user']`                    | Folder mana yang sebaiknya memicul modul ini                             |
| `disabled`          | `false`                              | Disables the `rlang` module.                                             |

### Variabel

| Variabel | Contoh        | Deskripsi                        |
| -------- | ------------- | -------------------------------- |
| version  | `v4.0.5`      | The version of `R`               |
| symbol   |               | Menyalin nilai dari opsi `style` |
| style    | `'blue bold'` | Menyalin nilai dari opsi `style` |

### Contoh

```toml
# ~/.config/starship.toml

[rlang]
format = 'with [📐 $version](blue bold) '
```
