# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated environment, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP] This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### Опции

| Параметр                   | По умолчанию                                            | Описание                                                                          |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | Формат модуля.                                                                    |
| `version_format`           | `'v${raw}'`                                             | The version format. Available vars are `raw`, `major`, `minor`, & `patch`.        |
| `symbol`                   | `'🧚 '`                                                 | Символ перед названием окружения.                                                 |
| `style`                    | `'yellow bold'`                                         | Стиль модуля.                                                                     |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | Which extensions should trigger this module.                                      |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | Which filenames should trigger this module.                                       |
| `detect_folders`           | `[]`                                                    | Which folders should trigger this module.                                         |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### Переменные

| Переменная   | Пример       | Описание                             |
| ------------ | ------------ | ------------------------------------ |
| version      | `v0.33.0`    | The version of `pixi`                |
| environment  | `py311`      | The current pixi environment         |
| project_name | `my-project` | The current pixi project name        |
| symbol       |              | Отражает значение параметра `symbol` |
| style        |              | Отражает значение параметра `style`  |

### Пример

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
