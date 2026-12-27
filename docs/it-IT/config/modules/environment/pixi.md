# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated environment, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP] This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### Opzioni

| Opzione                    | Default                                                 | Descrizione                                                                                 |
| -------------------------- | ------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | The format for the module.                                                                  |
| `version_format`           | `'v${raw}'`                                             | Il formato della versione. Le variabili disponibili sono `raw`, `major`, `minor`, & `patch` |
| `symbol`                   | `'🧚 '`                                                 | The symbol used before the environment name.                                                |
| `style`                    | `'yellow bold'`                                         | Lo stile per il modulo.                                                                     |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.            |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version.           |
| `detect_extensions`        | `[]`                                                    | Quali estensioni dovrebbero attivare questo modulo.                                         |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | Quali nomi di file dovrebbero attivare questo modulo.                                       |
| `detect_folders`           | `[]`                                                    | Quali cartelle dovrebbero attivare questo modulo.                                           |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                                 |

### Variables

| Variable     | Esempio      | Descrizione                          |
| ------------ | ------------ | ------------------------------------ |
| version      | `v0.33.0`    | The version of `pixi`                |
| environment  | `py311`      | The current pixi environment         |
| project_name | `my-project` | The current pixi project name        |
| symbol       |              | Mirrors the value of option `symbol` |
| style        |              | Mirrors the value of option `style`  |

### Esempio

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
