# Java

The `java` module shows the currently installed version of [Java](https://www.oracle.com/java/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `pom.xml`, `build.gradle.kts`, `build.sbt`, `.java-version`, `deps.edn`, `project.clj`, `build.boot`, or `.sdkmanrc` file
- The current directory contains a file with the `.java`, `.class`, `.gradle`, `.jar`, `.clj`, or `.cljc` extension

### Opciones

| Opción              | Predeterminado                                                                                                        | Descripción                                                                  |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'`                                                                              | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                                                                                                           | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['java', 'class', 'jar', 'gradle', 'clj', 'cljc']`                                                                   | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['pom.xml', 'build.gradle.kts', 'build.sbt', '.java-version', 'deps.edn', 'project.clj', 'build.boot', '.sdkmanrc']` | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                                                                                                  | Qué carpetas deberían activar este módulo.                                   |
| `simbol`            | `'☕ '`                                                                                                                | Una cadena de formato que representa el símbolo de Java                      |
| `style`             | `'red dimmed'`                                                                                                        | El estilo del módulo.                                                        |
| `disabled`          | `false`                                                                                                               | Disables the `java` module.                                                  |

### Variables

| Variable | Ejemplo | Descripción                            |
| -------- | ------- | -------------------------------------- |
| version  | `v14`   | The version of `java`                  |
| symbol   |         | Refleja el valor de la opción `symbol` |
| style\*  |         | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[java]
symbol = '🌟 '
```
