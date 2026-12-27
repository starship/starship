# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### Optionen

| Option              | Standartwert                             | Beschreibung                                                              |
| ------------------- | ---------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'` | Das Format für das Modul.                                                 |
| `version_format`    | `'v${raw}'`                              | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | Which extensions should trigger this module.                              |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | Which filenames should trigger this module.                               |
| `detect_folders`    | `['.metals']`                            | Which folders should trigger this module.                                 |
| `Symbol`            | `'🆂 '`                                  | A format string representing the symbol of Scala.                         |
| `style`             | `'red bold'`                             | Stil für dieses Modul.                                                    |
| `disabled`          | `false`                                  | Disables the `scala` module.                                              |

### Variables

| Variable | Beispiel | Beschreibung                          |
| -------- | -------- | ------------------------------------- |
| version  | `2.13.5` | The version of `scala`                |
| Symbol   |          | Spiegelt den Wert der Option `symbol` |
| style\*  |          | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
