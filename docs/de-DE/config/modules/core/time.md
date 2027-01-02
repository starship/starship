# Uhrzeit

Das `time` Modul zeigt die aktuelle **lokale** Zeit an.
The `time_format` configuration value is used by the [`jiff`](https://crates.io/crates/jiff) crate to control how the time is displayed. Schau dir [die chrono strftime Dokumentation](https://docs.rs/chrono/0.4.7/chrono/format/strftime/index.html) an, um die möglichen Optionen zu sehen.

> [!TIP] This module is disabled by default.
> Setze in deiner Konfiguration `disabled` auf `false` um es zu aktivieren.

### Optionen

| Option            | Standartwert            | Beschreibung                                                                                                                  |
| ----------------- | ----------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `format`          | `'at [$time]($style) '` | The format string for the module.                                                                                             |
| `use_12hr`        | `false`                 | Aktiviert 12-Stunden-Format                                                                                                   |
| `time_format`     | siehe unten             | Das Format zum Anzeigen der Uhrzeit in [chrono-Formatierung](https://docs.rs/chrono/0.4.7/chrono/format/strftime/index.html). |
| `style`           | `'bold yellow'`         | Stil für dieses Modul                                                                                                         |
| `utc_time_offset` | `'local'`               | Verwendetes Zeitzonen-Offset. Range from -24 &lt; x &lt; 24. Allows floats to accommodate 30/45 minute timezone offsets.      |
| `disabled`        | `true`                  | Deaktiviert das `time`-Modul.                                                                                                 |
| `time_range`      | `'-'`                   | Sets the time range during which the module will be shown. Times must be specified in 24-hours format                         |

If `use_12hr` is `true`, then `time_format` defaults to `'%r'`. Otherwise, it defaults to `'%T'`.
Manually setting `time_format` will override the `use_12hr` setting.

### Variables

| Variable | Beispiel   | Beschreibung                         |
| -------- | ---------- | ------------------------------------ |
| zeit     | `13:08:10` | The current time.                    |
| style\*  |            | Spiegelt den Wert der Option `style` |

\*: This variable can only be used as a part of a style string

### Beispiel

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
