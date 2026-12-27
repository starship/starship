# Crystal

The `crystal` module shows the currently installed version of [Crystal](https://crystal-lang.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `shard.yml` file
- The current directory contains a `.cr` file

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `symbole`           | `'🔮 '`                              | Le symbole utilisé avant d'afficher la version de crystal.                     |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold red'`                         | Le style pour le module.                                                       |
| `detect_extensions` | `['cr']`                             | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['shard.yml']`                      | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `disabled`          | `false`                              | Disables the `crystal` module.                                                 |

### Variables

| Variable | Exemple   | Description                            |
| -------- | --------- | -------------------------------------- |
| version  | `v0.32.1` | The version of `crystal`               |
| symbole  |           | Reflète la valeur de l'option `symbol` |
| style\*  |           | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[crystal]
format = 'via [✨ $version](bold blue) '
```
