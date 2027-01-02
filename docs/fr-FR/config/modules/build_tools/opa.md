# Open Policy Agent

The `opa` module shows the currently installed version of the OPA tool.
By default the module will be shown if the current directory contains a `.rego` file.

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🪖 '`                              | A format string representing the symbol of OPA.                                |
| `detect_extensions` | `['rego']`                           | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `[]`                                 | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold blue'`                        | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `opa` module.                                                     |

### Variables

| Variable | Exemple   | Description                            |
| -------- | --------- | -------------------------------------- |
| version  | `v0.44.0` | The version of `opa`                   |
| symbole  |           | Reflète la valeur de l'option `symbol` |
| style\*  |           | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[opa]
format = 'via [⛑️  $version](bold red) '
```
