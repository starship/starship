# Ruby

By default the `ruby` module shows the currently installed version of [Ruby](https://www.ruby-lang.org/).
The module will be shown if any of the following conditions are met:

- The current directory contains a `Gemfile` file
- The current directory contains a `.ruby-version` file
- The current directory contains a `.rb` file
- The environment variables `RUBY_VERSION` or `RBENV_VERSION` are set

Starship gets the current Ruby version by running `ruby -v`.

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                                                |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'💎 '`                              | A format string representing the symbol of Ruby.                         |
| `detect_extensions` | `['rb']`                             | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['Gemfile', '.ruby-version']`       | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                 | Folder mana yang sebaiknya memicul modul ini.                            |
| `detect_variables`  | `['RUBY_VERSION', 'RBENV_VERSION']`  | Which environment variables should trigger this module.                  |
| `style`             | `'bold red'`                         | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                              | Disables the `ruby` module.                                              |

### Variabel

| Variabel | Contoh   | Deskripsi                                   |
| -------- | -------- | ------------------------------------------- |
| version  | `v2.5.1` | The version of `ruby`                       |
| symbol   |          | Menyalin nilai dari opsi `style`            |
| style\*  |          | Menyalin nilai dari opsi `style`            |
| gemset   | `test`   | Optional, gets the current RVM gemset name. |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[ruby]
symbol = '🔺 '
```
