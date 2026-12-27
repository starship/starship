# Daml

The `daml` module shows the currently used [Daml](https://www.digitalasset.com/developers) SDK version when you are in the root directory of your Daml project. The `sdk-version` in the `daml.yaml` file will be used, unless it's overridden by the `DAML_SDK_VERSION` environment variable.
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `daml.yaml` file

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'Λ '`                               | A format string representing the symbol of Daml                                   |
| `style`             | `'bold cyan'`                        | Lo stile per il modulo.                                                           |
| `detect_extensions` | `[]`                                 | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['daml.yaml']`                      | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `disabled`          | `false`                              | Disables the `daml` module.                                                       |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v2.2.0` | The version of `daml`                |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[daml]
format = 'via [D $version](bold bright-green) '
```
