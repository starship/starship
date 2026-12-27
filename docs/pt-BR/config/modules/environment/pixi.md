# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated
environment and project name, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP]
> This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### Opções

| Opções                     | Padrão                                                  | Descrição                                                                         |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | O formato do módulo.                                                              |
| `version_format`           | `'v${raw}'`                                             | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch`.        |
| `símbolo`                  | `'🧚 '`                                                 | O simbolo usado antes do nome do environment.                                     |
| `style`                    | `'yellow bold'`                                         | O estilo do módulo.                                                               |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | Quais extensões devem ativar este módulo.                                         |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | Quais nomes de arquivos devem ativar este módulo.                                 |
| `detect_folders`           | `[]`                                                    | Quais pastas devem ativar este módulo.                                            |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### Variáveis

| Variável     | Exemplo      | Descrição                         |
| ------------ | ------------ | --------------------------------- |
| version      | `v0.33.0`    | The version of `pixi`             |
| environment  | `py311`      | The current pixi environment      |
| project_name | `my-project` | The current pixi project name     |
| symbol       |              | Espelha o valor da opção `symbol` |
| style        |              | Espelha o valor da opção `style`  |

### Exemplo

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
