# Typst

The `typst` module shows the current installed version of Typst used in a project.

By default, the module will be shown if any of the following conditions are met:

- Das aktuelle Verzeichnis enthält eine `template.typ`-Datei
- The current directory contains any `*.typ` file

### Optionen

| Option              | Standartwert                         | Beschreibung                                                              |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Das Format für das Modul.                                                 |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `Symbol`            | `'t '`                               | A format string representing the symbol of Typst                          |
| `style`             | `'bold #0093A7'`                     | Stil für dieses Modul.                                                    |
| `detect_extensions` | `['typ']`                            | Which extensions should trigger this module.                              |
| `detect_files`      | `['template.typ']`                   | Which filenames should trigger this module.                               |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module.                                 |
| `disabled`          | `false`                              | Disables the `typst` module.                                              |

### Variables

| Variable      | Beispiel       | Beschreibung                                    |
| ------------- | -------------- | ----------------------------------------------- |
| version       | `v0.9.0`       | The version of `typst`, alias for typst_version |
| typst_version | `standartwert` | The current Typst version                       |
| Symbol        |                | Spiegelt den Wert der Option `symbol`           |
| style\*       |                | Spiegelt den Wert der Option `style`            |

\*: This variable can only be used as a part of a style string
