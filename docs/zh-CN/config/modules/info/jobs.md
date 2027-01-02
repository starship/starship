# Jobs

The `jobs` module shows the current number of jobs running.
仅当有后台任务运行时，此组件才会显示。
The module will show the number of jobs running if the job count is at least
the `number_threshold` config value (2 by default). It will show a symbol if the
job count is at least the `symbol_threshold` config value (1 by default). You can
set both values to 0 in order to _always_ show the symbol and number of jobs,
even if there are 0 jobs running.

The default functionality is:

- 0 jobs -> Nothing is shown.
- 1 job -> `symbol` is shown.
- 2 jobs or more -> `symbol` + `number` are shown.

> [!WARNING] This module is not supported on tcsh.

> [!WARNING]
> The legacy `threshold` option has been removed. Use `number_threshold` and
> `symbol_threshold` instead.

### 配置项

| 选项                 | 默认值                           | 描述                                                                       |
| ------------------ | ----------------------------- | ------------------------------------------------------------------------ |
| `symbol_threshold` | `1`                           | Show `symbol` if the job count is at least `symbol_threshold`.           |
| `number_threshold` | `2`                           | Show the number of jobs if the job count is at least `number_threshold`. |
| `format`           | `'[$symbol$number]($style) '` | 组件格式化模板。                                                                 |
| `符号`               | `'✦'`                         | The string used to represent the `symbol` variable.                      |
| `style`            | `'bold blue'`                 | 此组件的样式。                                                                  |
| `disabled`         | `false`                       | 禁用 `jobs` 组件。                                                            |

### 变量

| 字段      | 示例  | 描述                                   |
| ------- | --- | ------------------------------------ |
| number  | `1` | The number of jobs                   |
| symbol  |     | Mirrors the value of option `symbol` |
| style\* |     | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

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
