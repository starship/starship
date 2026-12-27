# Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### Options

| Option              | Défaut                                   | Description                                                                    |
| ------------------- | ---------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [${symbol}(${version} )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                              | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `['.metals']`                            | Les dossiers qui activent ce module.                                           |
| `symbole`           | `'🆂 '`                                  | Une chaîne de caractères représentant le symbole de Scala.                     |
| `style`             | `'red bold'`                             | Le style pour le module.                                                       |
| `disabled`          | `false`                                  | Disables the `scala` module.                                                   |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `2.13.5` | The version of `scala`                 |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```
