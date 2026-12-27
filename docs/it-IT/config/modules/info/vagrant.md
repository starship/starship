# Vagrant

The `vagrant` module shows the currently installed version of [Vagrant](https://www.vagrantup.com/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `Vagrantfile` file

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'⍱ '`                               | A format string representing the symbol of Vagrant.                               |
| `detect_extensions` | `[]`                                 | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['Vagrantfile']`                    | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'cyan bold'`                        | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                              | Disables the `vagrant` module.                                                    |

### Variables

| Variable | Esempio          | Descrizione                          |
| -------- | ---------------- | ------------------------------------ |
| version  | `Vagrant 2.2.10` | The version of `Vagrant`             |
| symbol   |                  | Mirrors the value of option `symbol` |
| style\*  |                  | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[vagrant]
format = 'via [⍱ $version](bold white) '
```
