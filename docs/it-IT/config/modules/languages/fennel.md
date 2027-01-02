# Fennel

The `fennel` module shows the currently installed version of [Fennel](https://fennel-lang.org).
When enabled, the module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.fnl` extension

> [!WARNING]
> The legacy `detect_extentions` typo alias has been removed. Use `detect_extensions` instead.

> [!TIP] This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'🧅 '`                              | The symbol used before displaying the version of fennel.                          |
| `style`             | `'bold green'`                       | Lo stile per il modulo.                                                           |
| `detect_extensions` | `['fnl']`                            | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `[]`                                 | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `disabled`          | `true`                               | Disables the `fennel` module.                                                     |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v1.2.1` | The version of `fennel`              |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[fennel]
disabled = false
symbol = '⫰ '
```
