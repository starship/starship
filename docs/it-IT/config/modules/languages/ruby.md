# Ruby

By default the `ruby` module shows the currently installed version of [Ruby](https://www.ruby-lang.org/).
The module will be shown if any of the following conditions are met:

- The current directory contains a `Gemfile` file
- The current directory contains a `.ruby-version` file
- The current directory contains a `.rb` file
- The environment variables `RUBY_VERSION` or `RBENV_VERSION` are set

Starship gets the current Ruby version by running `ruby -v`.

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'💎 '`                              | A format string representing the symbol of Ruby.                                  |
| `detect_extensions` | `['rb']`                             | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['Gemfile', '.ruby-version']`       | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `detect_variables`  | `['RUBY_VERSION', 'RBENV_VERSION']`  | Which environment variables should trigger this module.                           |
| `style`             | `'bold red'`                         | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                              | Disables the `ruby` module.                                                       |

### Variables

| Variable | Esempio  | Descrizione                                 |
| -------- | -------- | ------------------------------------------- |
| version  | `v2.5.1` | The version of `ruby`                       |
| symbol   |          | Mirrors the value of option `symbol`        |
| style\*  |          | Mirrors the value of option `style`         |
| gemset   | `test`   | Optional, gets the current RVM gemset name. |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[ruby]
symbol = '🔺 '
```
