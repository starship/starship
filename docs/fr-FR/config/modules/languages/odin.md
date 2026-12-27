# Odin

The `odin` module shows the currently installed version of [Odin](https://odin-lang.org/). By default the module will be shown if the current directory contains a `.odin` file.

### Options

| Option              | Défaut                               | Description                                            |
| ------------------- | ------------------------------------ | ------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                      |
| `show_commit`       | `false`                              | Shows the commit as part of the version.               |
| `symbole`           | `'Ø '`                               | The symbol used before displaying the version of Odin. |
| `style`             | `'bold bright-blue'`                 | Le style pour le module.                               |
| `disabled`          | `false`                              | Disables the `odin` module.                            |
| `detect_extensions` | `['odin']`                           | Les extensions qui déclenchent ce module.              |
| `detect_files`      | `[]`                                 | Les fichiers qui activent ce module.                   |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                   |

### Variables

| Variable | Exemple       | Description                            |
| -------- | ------------- | -------------------------------------- |
| version  | `dev-2024-03` | The version of `odin`                  |
| symbole  |               | Reflète la valeur de l'option `symbol` |
| style\*  |               | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[odin]
format = 'via [󰹩 ($version )]($style)'
show_commit = true
```
