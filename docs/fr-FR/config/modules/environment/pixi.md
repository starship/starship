# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated
environment and project name, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP]
> This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### Options

| Option                     | Défaut                                                  | Description                                                                       |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | Format du module.                                                                 |
| `version_format`           | `'v${raw}'`                                             | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch`.   |
| `symbole`                  | `'🧚 '`                                                 | Le symbole utilisé avant le nom d'environnement.                                  |
| `style`                    | `'yellow bold'`                                         | Le style pour le module.                                                          |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | Les extensions qui déclenchent ce module.                                         |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | Les fichiers qui activent ce module.                                              |
| `detect_folders`           | `[]`                                                    | Les dossiers qui activent ce module.                                              |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### Variables

| Variable     | Exemple      | Description                            |
| ------------ | ------------ | -------------------------------------- |
| version      | `v0.33.0`    | The version of `pixi`                  |
| environment  | `py311`      | The current pixi environment           |
| project_name | `my-project` | The current pixi project name          |
| symbole      |              | Reflète la valeur de l'option `symbol` |
| style        |              | Reflète la valeur de l'option `style`  |

### Exemple

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
