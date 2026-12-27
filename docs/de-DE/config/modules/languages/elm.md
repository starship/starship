# Elm

The `elm` module shows the currently installed version of [Elm](https://elm-lang.org/).
By default the module will be shown if any of the following conditions are met:

- Das aktuelle Verzeichnis enthält eine `elm.json`-Datei
- Das aktuelle Verzeichnis enthält eine `elm-package.json`-Datei
- The current directory contains a `.elm-version` file
- The current directory contains a `elm-stuff` folder
- The current directory contains `*.elm` files

### Optionen

| Option              | Standartwert                                       | Beschreibung                                                              |
| ------------------- | -------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`               | Das Format für das Modul.                                                 |
| `version_format`    | `'v${raw}'`                                        | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `Symbol`            | `'🌳 '`                                            | A format string representing the symbol of Elm.                           |
| `detect_extensions` | `['elm']`                                          | Which extensions should trigger this module.                              |
| `detect_files`      | `['elm.json', 'elm-package.json', '.elm-version']` | Which filenames should trigger this module.                               |
| `detect_folders`    | `['elm-stuff']`                                    | Which folders should trigger this module.                                 |
| `style`             | `'cyan bold'`                                      | Stil für dieses Modul.                                                    |
| `disabled`          | `false`                                            | Disables the `elm` module.                                                |

### Variables

| Variable | Beispiel  | Beschreibung                          |
| -------- | --------- | ------------------------------------- |
| version  | `v0.19.1` | The version of `elm`                  |
| Symbol   |           | Spiegelt den Wert der Option `symbol` |
| style\*  |           | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[elm]
format = 'via [ $version](cyan bold) '
```
