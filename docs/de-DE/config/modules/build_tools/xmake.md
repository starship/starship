# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). By default the module will be activated if any of the following conditions are met:

- Das aktuelle Verzeichnis enthält eine `xmake.lua`-Datei

### Optionen

| Option              | Standartwert                         | Beschreibung                                                              |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Das Format für das Modul.                                                 |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `Symbol`            | `'△ '`                               | The symbol used before the version of xmake.                              |
| `detect_extensions` | `[]`                                 | Which extensions should trigger this module                               |
| `detect_files`      | `['xmake.lua']`                      | Which filenames should trigger this module                                |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module                                  |
| `style`             | `'bold green'`                       | Stil für dieses Modul.                                                    |
| `disabled`          | `false`                              | Disables the `xmake` module.                                              |

### Variables

| Variable | Beispiel | Beschreibung                          |
| -------- | -------- | ------------------------------------- |
| version  | `v2.9.5` | The version of xmake                  |
| Symbol   |          | Spiegelt den Wert der Option `symbol` |
| style\*  |          | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string
