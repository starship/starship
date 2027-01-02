# Buf

The `buf` module shows the currently installed version of [Buf](https://buf.build). By default, the module is shown if the current directory contains a [`buf.yaml`](https://docs.buf.build/configuration/v1/buf-yaml), [`buf.gen.yaml`](https://docs.buf.build/configuration/v1/buf-gen-yaml), or [`buf.work.yaml`](https://docs.buf.build/configuration/v1/buf-work-yaml) configuration file.

### Optionen

| Option              | Standartwert                                    | Beschreibung                                          |
| ------------------- | ----------------------------------------------- | ----------------------------------------------------- |
| `format`            | `'with [$symbol($version )]($style)'`           | The format for the `buf` module.                      |
| `version_format`    | `'v${raw}'`                                     | The version format.                                   |
| `Symbol`            | `'🐃 '`                                         | The symbol used before displaying the version of Buf. |
| `detect_extensions` | `[]`                                            | Which extensions should trigger this module.          |
| `detect_files`      | `['buf.yaml', 'buf.gen.yaml', 'buf.work.yaml']` | Which filenames should trigger this module.           |
| `detect_folders`    | `[]`                                            | Which folders should trigger this module.             |
| `style`             | `'bold blue'`                                   | Stil für dieses Modul.                                |
| `disabled`          | `false`                                         | Disables the `buf` module.                            |

### Variables

| Variable  | Beispiel | Beschreibung                          |
| --------- | -------- | ------------------------------------- |
| `version` | `v1.0.0` | The version of `buf`                  |
| `Symbol`  |          | Spiegelt den Wert der Option `symbol` |
| `style`\* |          | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[buf]
symbol = '🦬 '
```
