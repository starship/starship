# Fortran

The `fortran` module shows the current compiler version of Fortran.

### Opsi

| Opsi                | Bawaan                                                                                                                      | Deskripsi                                                                |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| `symbol`            | `'🅵  '`                                                                                                                    | The symbol used before displaying the version of Fortran.                |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                                                                | Format dari modul.                                                       |
| `version_format`    | `'${raw}'`                                                                                                                  | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold purple'`                                                                                                             | Gaya penataan untuk modul.                                               |
| `detect_extensions` | `['f', 'F', 'for', 'FOR', 'ftn', 'FTN', 'f77', 'F77', 'f90', 'F90', 'f95', 'F95','f03', 'F03', 'f08', 'F08', 'f18', 'F18']` | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['fpm.toml']`                                                                                                              | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                                                                                                        | Folder mana yang sebaiknya memicul modul ini.                            |
| `commands`          | `[ [ 'gfortran', '--version' ], [ 'flang', '--version' ], [ 'flang-new', '--version' ] ]`                                   | How to detect what the compiler is                                       |
| `disabled`          | `false`                                                                                                                     | Disables the `fortran` module.                                           |

### Variabel

| Variabel | Contoh   | Deskripsi                           |
| -------- | -------- | ----------------------------------- |
| name     | gfortran | The name of the compiler            |
| version  | `14.2.0` | The version of the Fortran compiler |
| symbol   |          | Menyalin nilai dari opsi `style`    |
| style\*  |          | Menyalin nilai dari opsi `style`    |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['myfortran', '--version']`. Starship will try executing each command until it gets a result on STDOUT.

If a Fortran compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/).
