# Java

The `java` module shows the currently installed version of [Java](https://www.oracle.com/java/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `pom.xml`, `build.gradle.kts`, `build.sbt`, `.java-version`, `deps.edn`, `project.clj`, `build.boot`, or `.sdkmanrc` file
- The current directory contains a file with the `.java`, `.class`, `.gradle`, `.jar`, `.clj`, or `.cljc` extension

### Options

| Option              | Défaut                                                                                                                | Description                                                                    |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [${symbol}(${version} )]($style)'`                                                                              | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                                                                                                           | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['java', 'class', 'jar', 'gradle', 'clj', 'cljc']`                                                                   | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['pom.xml', 'build.gradle.kts', 'build.sbt', '.java-version', 'deps.edn', 'project.clj', 'build.boot', '.sdkmanrc']` | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                                                                                                  | Les dossiers qui activent ce module.                                           |
| `symbole`           | `'☕ '`                                                                                                                | Une chaîne de caractères représentant le symbole de Java                       |
| `style`             | `'red dimmed'`                                                                                                        | Le style pour le module.                                                       |
| `disabled`          | `false`                                                                                                               | Disables the `java` module.                                                    |

### Variables

| Variable | Exemple | Description                            |
| -------- | ------- | -------------------------------------- |
| version  | `v14`   | The version of `java`                  |
| symbole  |         | Reflète la valeur de l'option `symbol` |
| style\*  |         | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[java]
symbol = '🌟 '
```
