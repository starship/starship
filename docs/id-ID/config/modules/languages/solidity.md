# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/)
The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### Opsi

| Opsi                | Bawaan                              | Deskripsi                                                                |
| ------------------- | ----------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version)]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'S '`                              | A format string representing the symbol of Solidity                      |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                       |
| `detect_extensions` | `['sol']`                           | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `[]`                                | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold blue'`                       | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                             | Disables this module.                                                    |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `v0.8.1` | The version of `solidity`        |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
