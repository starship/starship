# Maven

The `maven` module indicates the presence of a Maven project in the current directory. If the [Maven Wrapper](https://maven.apache.org/wrapper/) is enabled, the Maven version will be parsed from `.mvn/wrapper/maven-wrapper.properties` and shown.

Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `pom.xml` file.
- The current directory contains a `.mvn` directory.

If you use an alternate POM syntax (for example `pom.hocon`), add its filename to `detect_files`.

### Opciones

| Opción              | Predeterminado                       | Descripción                                                                  |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                                       |
| `version_format`    | `'v${raw}'`                          | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🅼 '`                              | A format string representing the symbol of Maven.                            |
| `detect_extensions` | `[]`                                 | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['pom.xml']`                        | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `['.mvn']`                           | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold bright-cyan'`                 | El estilo del módulo.                                                        |
| `disabled`          | `false`                              | Disables the `maven` module.                                                 |
| `recursive`         | `false`                              | Enables recursive finding for the `.mvn` directory.                          |

### Variables

| Variable | Ejemplo  | Descripción                            |
| -------- | -------- | -------------------------------------- |
| version  | `v3.2.0` | The version of `maven`                 |
| symbol   |          | Refleja el valor de la opción `symbol` |
| style\*  |          | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo
