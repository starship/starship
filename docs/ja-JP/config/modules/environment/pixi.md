# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated
environment and project name, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP]
> This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### オプション

| オプション                      | デフォルト                                                   | 説明                                                                                |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | module のフォーマットです。                                                                 |
| `version_format`           | `'v${raw}'`                                             | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch`.              |
| `記号`                       | `'🧚 '`                                                 | 環境名の直前に使用されるシンボルです。                                                               |
| `style`                    | `'yellow bold'`                                         | モジュールのスタイルです。                                                                     |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | どの拡張子がこのモジュールをアクティブにするか                                                           |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | どのファイル名がこのモジュールをアクティブにするか                                                         |
| `detect_folders`           | `[]`                                                    | どのフォルダーがこのモジュールをアクティブにするか                                                         |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### 変数

| 変数           | 設定例          | 説明                            |
| ------------ | ------------ | ----------------------------- |
| version      | `v0.33.0`    | The version of `pixi`         |
| environment  | `py311`      | The current pixi environment  |
| project_name | `my-project` | The current pixi project name |
| symbol       |              | オプション `symbol` の値をミラーする       |
| style        |              | オプション `style` の値をミラーする        |

### 設定例

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
