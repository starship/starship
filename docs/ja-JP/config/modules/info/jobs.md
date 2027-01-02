# ジョブ

The `jobs` module shows the current number of jobs running.
このモジュールは、実行中のバックグラウンドジョブがある場合にのみ表示されます。
The module will show the number of jobs running if the job count is at least
the `number_threshold` config value (2 by default). It will show a symbol if the
job count is at least the `symbol_threshold` config value (1 by default). You can
set both values to 0 in order to _always_ show the symbol and number of jobs,
even if there are 0 jobs running.

デフォルトの機能は次のとおりです。

- 0個のジョブ -> 何も表示しません。
- 1 job -> `symbol` is shown.
- 2 jobs or more -> `symbol` + `number` are shown.

> [!WARNING]
> This module is not supported on tcsh.

> [!WARNING]
> The legacy `threshold` option has been removed. Use `number_threshold` and
> `symbol_threshold` instead.

### オプション

| オプション              | デフォルト                         | 説明                                                                       |
| ------------------ | ----------------------------- | ------------------------------------------------------------------------ |
| `symbol_threshold` | `1`                           | Show `symbol` if the job count is at least `symbol_threshold`.           |
| `number_threshold` | `2`                           | Show the number of jobs if the job count is at least `number_threshold`. |
| `format`           | `'[$symbol$number]($style) '` | module のフォーマットです。                                                        |
| `記号`               | `'✦'`                         | The string used to represent the `symbol` variable.                      |
| `style`            | `'bold blue'`                 | モジュールのスタイルです。                                                            |
| `disabled`         | `false`                       | Disables the `jobs` module.                                              |

### 変数

| 変数      | 設定例 | 説明                      |
| ------- | --- | ----------------------- |
| number  | `1` | ジョブの数                   |
| symbol  |     | オプション `symbol` の値をミラーする |
| style\* |     | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[jobs]
symbol = '+ '
number_threshold = 4
symbol_threshold = 0
```

#### Changing process grouping behavior in fish

When using the Fish shell, Starship counts **job groups** instead of individual process IDs by default. This prevents overcounting when a pipeline has multiple processes but only one suspended group. To revert to the legacy PID-based counting, please add the following to your shell config:

```fish
set -g __starship_fish_use_job_groups "false"
```
