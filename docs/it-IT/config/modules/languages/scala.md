# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### Opzioni

| Opzione             | Default                                  | Descrizione                                                                       |
| ------------------- | ---------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                              | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `detect_extensions` | `['sbt', 'scala']`                       | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `['.metals']`                            | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `symbol`            | `'🆂 '`                                  | A format string representing the symbol of Scala.                                 |
| `style`             | `'red bold'`                             | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                                  | Disables the `scala` module.                                                      |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `2.13.5` | The version of `scala`               |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
