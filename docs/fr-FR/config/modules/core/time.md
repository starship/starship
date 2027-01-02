# Date et Heure

The `time` module shows the current **local** time.
The `time_format` configuration value is used by the [`jiff`](https://crates.io/crates/jiff) crate to control how the time is displayed. Take a look [at the jiff strftime docs](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) to see what options are available.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Options

| Option            | Défaut                  | Description                                                                                                                                                                               |
| ----------------- | ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `format`          | `'at [$time]($style) '` | La chaîne de format pour le module.                                                                                                                                                       |
| `use_12hr`        | `false`                 | Activer le format 12h                                                                                                                                                                     |
| `time_format`     | voir plus bas           | The [jiff format string](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) used to format the time.                                                                                |
| `style`           | `'bold yellow'`         | Le style utilisé par le module                                                                                                                                                            |
| `utc_time_offset` | `'local'`               | Définir le décalage horaire UTC à utiliser. Either an IANA time zone name or a range from -24 &lt; x &lt; 24. Accepte des nombres décimaux pour s'adapter aux décalages de 30/45 minutes. |
| `disabled`        | `true`                  | Disables the `time` module.                                                                                                                                                               |
| `time_range`      | `'-'`                   | Définit la plage de temps pendant laquelle le module sera affiché. Les heures doivent être spécifiées au format 24 heures                                                                 |

If `use_12hr` is `true`, then `time_format` defaults to `'%r'`. Otherwise, it defaults to `'%T'`.
Manually setting `time_format` will override the `use_12hr` setting.

### Variables

| Variable | Exemple    | Description                           |
| -------- | ---------- | ------------------------------------- |
| time     | `13:08:10` | L’heure actuelle.                     |
| style\*  |            | Reflète la valeur de l'option `style` |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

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
