# Bun

The `bun` module shows the currently installed version of the [bun](https://bun.sh) JavaScript runtime.
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `bun.lock` file
- The current directory contains a `bun.lockb` file
- The current directory contains a `bunfig.toml` file

### Opzioni

| Opzione             | Default                                    | Descrizione                                                                       |
| ------------------- | ------------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`       | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                                | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'🥟 '`                                    | A format string representing the symbol of Bun.                                   |
| `detect_extensions` | `[]`                                       | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                       | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'bold red'`                               | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                                    | Disables the `bun` module.                                                        |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v0.1.4` | The version of `bun`                 |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

#### Customize the format

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```
