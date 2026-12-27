# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated
environment and project name, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP]
> This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### 選項

| 選項                         | 預設                                                      | 說明                                                                                |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | 此模組的格式。                                                                           |
| `version_format`           | `'v${raw}'`                                             | The version format. Available vars are `raw`, `major`, `minor`, & `patch`.        |
| `符號`                       | `'🧚 '`                                                 | 環境名稱前使用的符號。                                                                       |
| `style`                    | `'yellow bold'`                                         | 這個模組的風格。                                                                          |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | 應觸發此模組的副檔名。                                                                       |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | 應觸發此模組的檔案名稱。                                                                      |
| `detect_folders`           | `[]`                                                    | 應觸發此模組的資料夾名稱。                                                                     |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### 變數

| 變數           | 範例           | 說明                            |
| ------------ | ------------ | ----------------------------- |
| version      | `v0.33.0`    | The version of `pixi`         |
| environment  | `py311`      | 目前的 pixi 環境                   |
| project_name | `my-project` | The current pixi project name |
| symbol       |              | 對應 `symbol` 選項的設定值            |
| style        |              | 對應 `style` 選項的設定值             |

### 範例

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
