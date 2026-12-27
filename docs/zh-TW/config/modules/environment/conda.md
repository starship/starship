# Conda

The `conda` module shows the current [Conda](https://docs.conda.io/en/latest/) environment, if `$CONDA_DEFAULT_ENV` is set.

> [!TIP]
> This does not suppress conda's own prompt modifier, you may want to run `conda config --set changeps1 False`.
> If you use [pixi](https://pixi.sh), you can disable pixi's prompt modifier by running `pixi config set shell.change-ps1 false`.

### 選項

| 選項                  | 預設                                     | 說明                                                                                                                                                                                                                 |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to, if the environment was created via `conda create -p [path]`. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `符號`                | `'🅒 '`                                | 環境名稱前使用的符號。                                                                                                                                                                                                        |
| `style`             | `'bold green'`                         | 這個模組的風格。                                                                                                                                                                                                           |
| `format`            | `'via [$symbol$environment]($style) '` | 此模組的格式。                                                                                                                                                                                                            |
| `ignore_base`       | `true`                                 | Ignores `base` environment when activated.                                                                                                                                                                         |
| `detect_env_vars`   | `["!PIXI_ENVIRONMENT_NAME"]`           | Which environment variable(s) should trigger this module. If it's a pixi environment, this module is not being triggered by default.                                                                               |
| `disabled`          | `false`                                | Disables the `conda` module.                                                                                                                                                                                       |

### 變數

| 變數          | 範例           | 說明                 |
| ----------- | ------------ | ------------------ |
| environment | `astronauts` | 目前的 conda 環境       |
| symbol      |              | 對應 `symbol` 選項的設定值 |
| style\*     |              | 對應 `style` 選項的設定值  |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[conda]
format = '[$symbol$environment](dimmed green) '
```
