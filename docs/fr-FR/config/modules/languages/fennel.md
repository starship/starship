# Fennel

The `fennel` module shows the currently installed version of [Fennel](https://fennel-lang.org).
When enabled, the module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.fnl` extension

> [!WARNING]
> The legacy `detect_extentions` typo alias has been removed. Use `detect_extensions` instead.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🧅 '`                              | The symbol used before displaying the version of fennel.                       |
| `style`             | `'bold green'`                       | Le style pour le module.                                                       |
| `detect_extensions` | `['fnl']`                            | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `[]`                                 | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `disabled`          | `true`                               | Disables the `fennel` module.                                                  |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v1.2.1` | The version of `fennel`                |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[fennel]
disabled = false
symbol = '⫰ '
```
