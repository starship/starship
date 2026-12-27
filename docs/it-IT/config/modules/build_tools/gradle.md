# Gradle

The `gradle` module shows the version of the [Gradle Wrapper](https://docs.gradle.org/current/userguide/gradle_wrapper.html) currently used in the project directory.

By default the module will be shown if any of the following conditions are met:

- The current directory contains a `gradle/wrapper/gradle-wrapper.properties` directory.
- The current directory contains a file ending with `.gradle` or `.gradle.kts`.

The `gradle` module is only able to read your Gradle Wrapper version from your config file, we don't execute your wrapper, because of the security concerns.

### Opzioni

| Opzione             | Default                              | Descrizione                                                                       |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                          | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'🅶 '`                              | A format string representing the symbol of Gradle.                                |
| `detect_extensions` | `['gradle', 'gradle.kts']`           | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `[]`                                 | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `['gradle']`                         | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'bold bright-cyan'`                 | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                              | Disables the `gradle` module.                                                     |
| `recursive`         | `false`                              | Enables recursive finding for the `gradle` directory.                             |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v7.5.1` | The version of `gradle`              |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string
