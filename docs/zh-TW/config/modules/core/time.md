# 時間

The `time` module shows the current **local** time.
The `time_format` configuration value is used by the [`jiff`](https://crates.io/crates/jiff) crate to control how the time is displayed. Take a look [at the jiff strftime docs](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) to see what options are available.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項                | 預設                      | 說明                                                                                                         |
| ----------------- | ----------------------- | ---------------------------------------------------------------------------------------------------------- |
| `format`          | `'at [$time]($style) '` | 此模組的格式。                                                                                                    |
| `use_12hr`        | `false`                 | 啟用 12 小時格式。                                                                                                |
| `time_format`     | 請看下列                    | The [jiff format string](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) used to format the time. |
| `style`           | `'bold yellow'`         | 這個模組的時間的風格。                                                                                                |
| `utc_time_offset` | `'local'`               | 設定相對於 UTC 的時差。 Either an IANA time zone name or a range from -24 &lt; x &lt; 24. 允許使用浮點數來表示 30/45 分鐘時差的時區。 |
| `disabled`        | `true`                  | Disables the `time` module.                                                                                |
| `time_range`      | `'-'`                   | Sets the time range during which the module will be shown. Times must be specified in 24-hours format      |

If `use_12hr` is `true`, then `time_format` defaults to `'%r'`. Otherwise, it defaults to `'%T'`.
Manually setting `time_format` will override the `use_12hr` setting.

### 變數

| 變數      | 範例         | 說明                |
| ------- | ---------- | ----------------- |
| 時間      | `13:08:10` | 目前時間。             |
| style\* |            | 對應 `style` 選項的設定值 |

\*: 此變數僅能用於 style 字串的一部分

### 範例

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
