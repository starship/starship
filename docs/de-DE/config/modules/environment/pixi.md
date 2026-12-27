# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated environment, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP] This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### Optionen

| Option                     | Standartwert                                            | Beschreibung                                                                      |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | Das Format für das Modul.                                                         |
| `version_format`           | `'v${raw}'`                                             | The version format. Available vars are `raw`, `major`, `minor`, & `patch`.        |
| `Symbol`                   | `'🧚 '`                                                 | Symbol das vor dem Umgebungsnamen angezeigt wird.                                 |
| `style`                    | `'yellow bold'`                                         | Stil für dieses Modul.                                                            |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | Which extensions should trigger this module.                                      |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | Which filenames should trigger this module.                                       |
| `detect_folders`           | `[]`                                                    | Which folders should trigger this module.                                         |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### Variables

| Variable     | Beispiel     | Beschreibung                          |
| ------------ | ------------ | ------------------------------------- |
| version      | `v0.33.0`    | The version of `pixi`                 |
| environment  | `py311`      | The current pixi environment          |
| project_name | `my-project` | The current pixi project name         |
| Symbol       |              | Spiegelt den Wert der Option `symbol` |
| style        |              | Spiegelt den Wert der Option `style`  |

### Beispiel

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
