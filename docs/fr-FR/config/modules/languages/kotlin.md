# Kotlin

The `kotlin` module shows the currently installed version of [Kotlin](https://kotlinlang.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `.kt` or a `.kts` file

### Options

| Option              | Défaut                               | Description                                                                         |
| ------------------- | ------------------------------------ | ----------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                                   |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch`      |
| `detect_extensions` | `['kt', 'kts']`                      | Les extensions qui déclenchent ce module.                                           |
| `detect_files`      | `[]`                                 | Les fichiers qui activent ce module.                                                |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                                |
| `symbole`           | `'🅺 '`                              | Une chaîne de caractères représentant le symbole de Kotlin.                         |
| `style`             | `'bold blue'`                        | Le style pour le module.                                                            |
| `kotlin_binary`     | `'kotlin'`                           | Configure le binaire kotlin que Starship exécute lors de l'obtention de la version. |
| `disabled`          | `false`                              | Disables the `kotlin` module.                                                       |

### Variables

| Variable | Exemple   | Description                            |
| -------- | --------- | -------------------------------------- |
| version  | `v1.4.21` | The version of `kotlin`                |
| symbole  |           | Reflète la valeur de l'option `symbol` |
| style\*  |           | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[kotlin]
symbol = '🅺 '
```

```toml
# ~/.config/starship.toml

[kotlin]
# Uses the Kotlin Compiler binary to get the installed version
kotlin_binary = 'kotlinc'
```
