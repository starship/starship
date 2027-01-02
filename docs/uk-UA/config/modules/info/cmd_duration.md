# Command Duration – час виконання

Модуль `cmd_duration` показує, скільки часу виконувалась  остання команда.
The module will be shown only if the command took at least the `min_time` config
value (two seconds by default).

> [!WARNING] Попередження
> Не перехоплюйте trap DEBUG у Bash
>
> Якщо ви запускаєте Starship у `bash`, не вмикайте `DEBUG trap` після запуску `eval $(starship init $0)`, бо цей модуль **не працюватиме**.

Користувачі Bash, яким потрібна функціональність, подібна до preexec, можуть скористатися [фреймворком bash_preexec від rcaloras](https://github.com/rcaloras/bash-preexec).
Просто визначте масиви `preexec_function` і `precmd_functions` перед запуском `eval $(starship init $0)`, а потім продовжуйте як зазвичай.

### Параметри

| Параметр               | Стандартно                    | Опис                                                                                                                                                                |
| ---------------------- | ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `min_time`             | `2_000`                       | Найменший час виконання для показу (в мілісекундах).                                                                                                                |
| `show_milliseconds`    | `false`                       | Показувати мілісекунди на додачу для секунд.                                                                                                                        |
| `duration_format`      | `'default'`                   | Duration rendering preset (`'default'`, `'legacy'`, `'clock'`) or a `[cmd_duration.duration_format]` table exposing `jiff`'s friendly formatter options.            |
| `format`               | `'took [$duration]($style) '` | Формат модуля.                                                                                                                                                      |
| `style`                | `'bold yellow'`               | Стиль модуля.                                                                                                                                                       |
| `disabled`             | `false`                       | Вимикає модуль `cmd_duration`.                                                                                                                                      |
| `show_notifications`   | `false`                       | Показувати сповіщення на робочому столі після закінчення команди.                                                                                                   |
| `min_time_to_notify`   | `45_000`                      | Найменший час виконання для сповіщення (в мілісекундах).                                                                                                            |
| `notification_timeout` |                               | Тривалість показу сповіщення (у мілісекундах). Якщо не налаштовано, час очікування сповіщень визначатиметься демоном. Не всі демони сповіщень підтримують цю опцію. |

#### `duration_format` Presets

- `'default'`: Compact `jiff` friendly format with no spaces and zero-valued units omitted (e.g. `1m30s`, `1d`). Milliseconds are included only when `show_milliseconds = true` (e.g. `10s500ms`).
- `'legacy'`: Legacy Starship format that keeps intermediate and trailing zero units (e.g. `1d0h0m0s`, `10s0ms`).
- `'clock'`: Adaptive clock format: `MM:SS` under 1 hour (e.g. `01:30`), `HH:MM:SS` at 1 hour or more (e.g. `02:48:30`), with `.mmm` appended when `show_milliseconds = true`.

#### `[cmd_duration.duration_format]` Options

Instead of a preset name, `duration_format` can be a table exposing `jiff::fmt::friendly::SpanPrinter` and `jiff::SpanRound` options:

| Параметр                 | Стандартно      | Опис                                                                                                                                                                                                 |
| ------------------------ | --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `designator`             | `'compact'`     | Unit label style: `'verbose'`, `'short'`, `'compact'`, or `'human_time'`.                                                                                                                            |
| `spacing`                | `'none'`        | Whitespace between units and designators: `'none'`, `'between_units'`, or `'between_units_and_designators'`.                                                                                         |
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

### Змінні

| Змінна   | Приклад  | Опис                                    |
| -------- | -------- | --------------------------------------- |
| duration | `16m40s` | Час, витрачений на виконання команди    |
| style\*  |          | Віддзеркалює значення параметра `style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклад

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
