# 工作

The `jobs` module shows the current number of jobs running.
這個模組只會在有背景工作正在執行時顯示。
The module will show the number of jobs running if the job count is at least
the `number_threshold` config value (2 by default). It will show a symbol if the
job count is at least the `symbol_threshold` config value (1 by default). You can
set both values to 0 in order to _always_ show the symbol and number of jobs,
even if there are 0 jobs running.

The default functionality is:

- 0 jobs -> Nothing is shown.
- 1 job -> `symbol` is shown.
- 2 jobs or more -> `symbol` + `number` are shown.

> [!WARNING]
> This module is not supported on tcsh.

> [!WARNING]
> The legacy `threshold` option has been removed. Use `number_threshold` and
> `symbol_threshold` instead.

### 選項

| 選項                 | 預設                            | 說明                                                                       |
| ------------------ | ----------------------------- | ------------------------------------------------------------------------ |
| `symbol_threshold` | `1`                           | Show `symbol` if the job count is at least `symbol_threshold`.           |
| `number_threshold` | `2`                           | Show the number of jobs if the job count is at least `number_threshold`. |
| `format`           | `'[$symbol$number]($style) '` | 此模組的格式。                                                                  |
| `符號`               | `'✦'`                         | The string used to represent the `symbol` variable.                      |
| `style`            | `'bold blue'`                 | 這個模組的風格。                                                                 |
| `disabled`         | `false`                       | Disables the `jobs` module.                                              |

### 變數

| 變數      | 範例  | 說明                 |
| ------- | --- | ------------------ |
| number  | `1` | The number of jobs |
| symbol  |     | 對應 `symbol` 選項的設定值 |
| style\* |     | 對應 `style` 選項的設定值  |

\*: 此變數僅能用於 style 字串的一部分

### 範例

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
