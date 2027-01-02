# 時刻

The `time` module shows the current **local** time.
The `time_format` configuration value is used by the [`jiff`](https://crates.io/crates/jiff) crate to control how the time is displayed. Take a look [at the jiff strftime docs](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) to see what options are available.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション             | デフォルト                   | 説明                                                                                                                         |
| ----------------- | ----------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `format`          | `'at [$time]($style) '` | モジュールのフォーマット文字列。                                                                                                           |
| `use_12hr`        | `false`                 | 12時間のフォーマットを有効にします。                                                                                                        |
| `time_format`     | この表の下を参照してください          | The [jiff format string](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) used to format the time.                 |
| `style`           | `'bold yellow'`         | モジュールのスタイルです。                                                                                                              |
| `utc_time_offset` | `'local'`               | 使用するUTCオフセットを設定します。 Either an IANA time zone name or a range from -24 &lt; x &lt; 24. フロートが30/45分のタイムゾーンオフセットに対応できるようにします。 |
| `disabled`        | `true`                  | Disables the `time` module.                                                                                                |
| `time_range`      | `'-'`                   | モジュールを表示する時間帯を設定します。時刻は24時間形式で指定する必要があります。                                                                                 |

If `use_12hr` is `true`, then `time_format` defaults to `'%r'`. Otherwise, it defaults to `'%T'`.
Manually setting `time_format` will override the `use_12hr` setting.

### 変数

| 変数      | 設定例        | 説明                     |
| ------- | ---------- | ---------------------- |
| time    | `13:08:10` | 現在時刻                   |
| style\* |            | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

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
