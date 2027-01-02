# 时间

The `time` module shows the current **local** time.
The `time_format` configuration value is used by the [`jiff`](https://crates.io/crates/jiff) crate to control how the time is displayed. Take a look [at the jiff strftime docs](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) to see what options are available.

> [!TIP] This module is disabled by default.
> 若要启用此组件，请在配置文件中设置 `disable` 字段为 `false`。

### 配置项

| 选项                | 默认值                     | 描述                                                                                                        |
| ----------------- | ----------------------- | --------------------------------------------------------------------------------------------------------- |
| `format`          | `'at [$time]($style) '` | The format string for the module.                                                                         |
| `use_12hr`        | `false`                 | 启用 12 小时格式                                                                                                |
| `time_format`     | 见下文解释                   | 选项                                                                                                        |
| `style`           | `'bold yellow'`         | 显示时间的样式。                                                                                                  |
| `utc_time_offset` | `'local'`               | 设置所用 UTC 偏移量。 Either an IANA time zone name or a range from -24 &lt; x &lt; 24. 允许使用浮点数来得到 30/45 分钟的时区偏移。 |
| `disabled`        | `true`                  | 描述                                                                                                        |
| `time_range`      | `'-'`                   | Sets the time range during which the module will be shown. Times must be specified in 24-hours format     |

If `use_12hr` is `true`, then `time_format` defaults to `'%r'`. Otherwise, it defaults to `'%T'`.
Manually setting `time_format` will override the `use_12hr` setting.

### 变量

| 字段      | 示例         | 描述                                  |
| ------- | ---------- | ----------------------------------- |
| time    | `13:08:10` | 当前时间                                |
| style\* |            | Mirrors the value of option `style` |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

#### With UTC offset

```toml
# ~/.config/starship.toml

[time]
disabled = false
format = '🕙[\[ $time \]]($style) '
time_format = '%T'
utc_time_offset = '-5'
time_range = '10:00:00-14:00:00'
```

#### With Timezone name

```toml
# ~/.config/starship.toml

[time]
disabled = false
time_format = '%T'
utc_time_offset = 'Europe/Berlin'
```
