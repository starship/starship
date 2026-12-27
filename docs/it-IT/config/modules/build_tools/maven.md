# Maven

The `maven` module indicates the presence of a Maven project in the current directory. If the [Maven Wrapper](https://maven.apache.org/wrapper/) is enabled, the Maven version will be parsed from `.mvn/wrapper/maven-wrapper.properties` and shown.

By default the module will be shown if any of the following conditions are met:

- The current directory contains a `pom.xml` file.
- The current directory contains a `.mvn` directory.

If you use an alternate POM syntax (for example `pom.hocon`), add its filename to `detect_files`.

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'🅼 '`                              | A format string representing the symbol of Maven.                                 |
| `detect_extensions` | `[]`                                 | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['pom.xml']`                        | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `['.mvn']`                           | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'bold bright-cyan'`                 | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                              | Disables the `maven` module.                                                      |
| `recursive`         | `false`                              | Enables recursive finding for the `.mvn` directory.                               |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v3.2.0` | The version of `maven`               |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string
