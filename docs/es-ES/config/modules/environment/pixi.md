# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated
environment and project name, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP]
> This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### Opciones

| Opción                     | Predeterminado                                          | Descripción                                                                       |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | El formato del módulo.                                                            |
| `version_format`           | `'v${raw}'`                                             | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch`.     |
| `simbol`                   | `'🧚 '`                                                 | El símbolo usado antes del nombre del entorno.                                    |
| `style`                    | `'yellow bold'`                                         | El estilo del módulo.                                                             |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | Qué extensiones deberían activar este módulo.                                     |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | Qué nombres de archivo deberían activar este módulo.                              |
| `detect_folders`           | `[]`                                                    | Qué carpetas deberían activar este módulo.                                        |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### Variables

| Variable     | Ejemplo      | Descripción                            |
| ------------ | ------------ | -------------------------------------- |
| version      | `v0.33.0`    | The version of `pixi`                  |
| environment  | `py311`      | The current pixi environment           |
| project_name | `my-project` | The current pixi project name          |
| symbol       |              | Refleja el valor de la opción `symbol` |
| style        |              | Refleja el valor de la opción `style`  |

### Ejemplo

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
