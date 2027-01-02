# Tiempo de ejecución

The `cmd_duration` module shows how long the last command took to execute.
The module will be shown only if the command took at least the `min_time` config
value (two seconds by default).

> [!WARNING]
> Do not hook the DEBUG trap in Bash
>
> If you are running Starship in `bash`, do not hook the `DEBUG` trap after running
> `eval $(starship init $0)`, or this module **will** break.

Bash users who need preexec-like functionality can use
[rcaloras's bash_preexec framework](https://github.com/rcaloras/bash-preexec).
Simply define the arrays `preexec_functions` and `precmd_functions` before
running `eval $(starship init $0)`, and then proceed as normal.

### Opciones

| Opción                 | Predeterminado                | Descripción                                                                                                                                                                                                  |
| ---------------------- | ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `min_time`             | `2_000`                       | Duración más corta para mostrar el tiempo (en milisegundos).                                                                                                                                                 |
| `show_milliseconds`    | `false`                       | Mostrar milisegundos además de segundos para la duración.                                                                                                                                                    |
| `duration_format`      | `'default'`                   | Duration rendering preset (`'default'`, `'legacy'`, `'clock'`) or a `[cmd_duration.duration_format]` table exposing `jiff`'s friendly formatter options.                                                     |
| `format`               | `'took [$duration]($style) '` | El formato del módulo.                                                                                                                                                                                       |
| `style`                | `'bold yellow'`               | El estilo del módulo.                                                                                                                                                                                        |
| `disabled`             | `false`                       | Disables the `cmd_duration` module.                                                                                                                                                                          |
| `show_notifications`   | `false`                       | Muestra notificaciones de escritorio cuando se complete el comando.                                                                                                                                          |
| `min_time_to_notify`   | `45_000`                      | Duración más corta para la notificación (en milisegundos).                                                                                                                                                   |
| `notification_timeout` |                               | Duración para mostrar la notificación (en milisegundos). Si no se establece, el tiempo de espera para notificar será determinado por el demonio. No todos los demonios de notificaciones honran esta opción. |

#### `duration_format` Presets

- `'default'`: Compact `jiff` friendly format with no spaces and zero-valued units omitted (e.g. `1m30s`, `1d`). Milliseconds are included only when `show_milliseconds = true` (e.g. `10s500ms`).
- `'legacy'`: Legacy Starship format that keeps intermediate and trailing zero units (e.g. `1d0h0m0s`, `10s0ms`).
- `'clock'`: Adaptive clock format: `MM:SS` under 1 hour (e.g. `01:30`), `HH:MM:SS` at 1 hour or more (e.g. `02:48:30`), with `.mmm` appended when `show_milliseconds = true`.

#### `[cmd_duration.duration_format]` Options

Instead of a preset name, `duration_format` can be a table exposing `jiff::fmt::friendly::SpanPrinter` and `jiff::SpanRound` options:

| Opción                   | Predeterminado  | Descripción                                                                                                                                                                                          |
| ------------------------ | --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `designator`             | `'compact'`     | Unit label style: `'verbose'`, `'short'`, `'compact'`, or `'human_time'`.                                                                                                                            |
| `spacing`                | `'ninguno'`     | Whitespace between units and designators: `'none'`, `'between_units'`, or `'between_units_and_designators'`.                                                                                         |
| `direction`              | `'auto'`        | Sign/direction formatting: `'auto'`, `'sign'`, `'force_sign'`, or `'suffix'`.                                                                                                                        |
| `comma_after_designator` | `false`         | Print a comma after each unit designator.                                                                                                                                                            |
| `hours_minutes_seconds`  | `false`         | Format hours, minutes, and seconds in `HH:MM:SS` style.                                                                                                                                              |
| `fractional`             |                 | Render a unit fractionally: `'hour'`, `'minute'`, `'second'`, `'millisecond'`, or `'microsecond'`.                                                                                                   |
| `precision`              |                 | Fixed number of fractional digits (`0`–`9`) when `fractional` or `hours_minutes_seconds` is enabled.                                                                                                 |
| `padding`                |                 | Minimum digit width for unit values (zero-padded).                                                                                                                                                   |
| `zero_unit`              |                 | Unit to display when the duration is zero: `'week'`, `'day'`, `'hour'`, `'minute'`, `'second'`, or `'millisecond'`. Defaults to `smallest_unit` / `show_milliseconds`.                               |
| `largest_unit`           | `'day'`         | Largest unit to balance durations into: `'week'`, `'day'`, `'hour'`, `'minute'`, `'second'`, or `'millisecond'`.                                                                                     |
| `smallest_unit`          |                 | Smallest unit to round to: `'week'`, `'day'`, `'hour'`, `'minute'`, `'second'`, or `'millisecond'`. Defaults to `'millisecond'` if `show_milliseconds` or `fractional` is set, otherwise `'second'`. |
| `round_mode`             | `'half_expand'` | Rounding mode: `'trunc'`, `'ceil'`, `'floor'`, `'expand'`, `'half_ceil'`, `'half_floor'`, `'half_trunc'`, `'half_expand'`, or `'half_even'`.                                                         |

### Variables

| Variable | Ejemplo  | Descripción                                |
| -------- | -------- | ------------------------------------------ |
| duration | `16m40s` | El tiempo que tardó en ejecutar el comando |
| style\*  |          | Refleja el valor de la opción `style`      |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[cmd_duration]
min_time = 500
format = 'underwent [$duration](bold yellow)'
duration_format = 'clock'
```

```toml
# ~/.config/starship.toml

[cmd_duration]
min_time = 500

[cmd_duration.duration_format]
designator = 'short'
spacing = 'between_units'
fractional = 'second'
precision = 2
```
