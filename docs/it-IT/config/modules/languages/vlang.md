# V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### Opzioni

| Opzione             | Default                                      | Descrizione                                                                       |
| ------------------- | -------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`         | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                                  | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'V '`                                       | Una stringa di formato che rappresenta il simbolo di V                            |
| `detect_extensions` | `['v']`                                      | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                         | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'blu grassetto'`                            | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                                      | Disabilita il modulo `vlang`.                                                     |

### Variables

| Variable | Esempio | Descrizione                          |
| -------- | ------- | ------------------------------------ |
| version  | `v0.2`  | The version of `v`                   |
| symbol   |         | Mirrors the value of option `symbol` |
| style\*  |         | Mirrors the value of option `style`  |

### Esempio

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```
