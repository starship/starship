# Conda

The `conda` module shows the current [Conda](https://docs.conda.io/en/latest/) environment, if `$CONDA_DEFAULT_ENV` is set.

> [!TIP]
> This does not suppress conda's own prompt modifier, you may want to run `conda config --set changeps1 False`.
> If you use [pixi](https://pixi.sh), you can disable pixi's prompt modifier by running `pixi config set shell.change-ps1 false`.

### オプション

| オプション               | デフォルト                                  | 説明                                                                                                                                                                                                                 |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to, if the environment was created via `conda create -p [path]`. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `記号`                | `'🅒 '`                                | 環境名の直前に使用されるシンボルです。                                                                                                                                                                                                |
| `style`             | `'bold green'`                         | モジュールのスタイルです。                                                                                                                                                                                                      |
| `format`            | `'via [$symbol$environment]($style) '` | module のフォーマットです。                                                                                                                                                                                                  |
| `ignore_base`       | `true`                                 | Ignores `base` environment when activated.                                                                                                                                                                         |
| `detect_env_vars`   | `["!PIXI_ENVIRONMENT_NAME"]`           | このモジュールを活性化する環境変数。 If it's a pixi environment, this module is not being triggered by default.                                                                                                                      |
| `disabled`          | `false`                                | Disables the `conda` module.                                                                                                                                                                                       |

### 変数

| 変数          | 設定例          | 説明                      |
| ----------- | ------------ | ----------------------- |
| environment | `astronauts` | 現在の conda 環境            |
| symbol      |              | オプション `symbol` の値をミラーする |
| style\*     |              | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[conda]
format = '[$symbol$environment](dimmed green) '
```
