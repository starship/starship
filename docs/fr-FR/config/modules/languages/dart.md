# Dart

The `dart` module shows the currently installed version of [Dart](https://dart.dev/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a file with `.dart` extension
- The current directory contains a `.dart_tool` directory
- The current directory contains a `pubspec.yaml`, `pubspec.yml` or `pubspec.lock` file

### Options

| Option              | Défaut                                            | Description                                                                    |
| ------------------- | ------------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`              | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                                       | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🎯 '`                                           | Une chaîne de caractères représentant le symbole de Dart                       |
| `detect_extensions` | `['dart']`                                        | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['pubspec.yaml', 'pubspec.yml', 'pubspec.lock']` | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `['.dart_tool']`                                  | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold blue'`                                     | Le style pour le module.                                                       |
| `disabled`          | `false`                                           | Disables the `dart` module.                                                    |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v2.8.4` | The version of `dart`                  |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[dart]
format = 'via [🔰 $version](bold red) '
```
