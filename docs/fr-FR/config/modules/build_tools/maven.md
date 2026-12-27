# Maven

The `maven` module indicates the presence of a Maven project in the current directory. If the [Maven Wrapper](https://maven.apache.org/wrapper/) is enabled, the Maven version will be parsed from `.mvn/wrapper/maven-wrapper.properties` and shown.

Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `pom.xml` file.
- The current directory contains a `.mvn` directory.

If you use an alternate POM syntax (for example `pom.hocon`), add its filename to `detect_files`.

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🅼 '`                              | A format string representing the symbol of Maven.                              |
| `detect_extensions` | `[]`                                 | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['pom.xml']`                        | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `['.mvn']`                           | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold bright-cyan'`                 | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `maven` module.                                                   |
| `recursive`         | `false`                              | Enables recursive finding for the `.mvn` directory.                            |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v3.2.0` | The version of `maven`                 |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style
