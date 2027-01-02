# Jobs

Модуль `jobs` показує поточну кількість завдань, що виконуються зараз.
Модуль показуватиметься лише у випадку наявності фонових завдань.
The module will show the number of jobs running if the job count is at least
the `number_threshold` config value (2 by default). It will show a symbol if the
job count is at least the `symbol_threshold` config value (1 by default). You can
set both values to 0 in order to _always_ show the symbol and number of jobs,
even if there are 0 jobs running.

Стандартний функціонал:

- 0 завдань -> нічого не показується.
- 1 завдання -> показується `symbol`.
- 2 чи більше завдань -> показується `symbol` + `число`.

> [!WARNING] Попередження Цей модуль не підтримується на tcsh.

> [!WARNING]
> The legacy `threshold` option has been removed. Use `number_threshold` and
> `symbol_threshold` instead.

### Параметри

| Параметр           | Стандартно                    | Опис                                                                            |
| ------------------ | ----------------------------- | ------------------------------------------------------------------------------- |
| `symbol_threshold` | `1`                           | Показувати символ `symbol`, якщо кількість завдань не менше `symbol_threshold`. |
| `number_threshold` | `2`                           | Показувати кількість завдань, якщо їх кількість не менша за `number_threshold`. |
| `format`           | `'[$symbol$number]($style) '` | Формат модуля.                                                                  |
| `символ`           | `'✦'`                         | Змінна для визначення символу `symbol`.                                         |
| `style`            | `'bold blue'`                 | Стиль модуля.                                                                   |
| `disabled`         | `false`                       | Вимикає модуль `jobs`.                                                          |

### Змінні

| Змінна  | Приклад | Опис                                    |
| ------- | ------- | --------------------------------------- |
| number  | `1`     | Кількість завдань                       |
| symbol  |         | Віддзеркалює значення параметра `style` |
| style\* |         | Віддзеркалює значення параметра `style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

### Приклади

```toml
# ~/.config/starship.toml

[jobs]
символ = '+ '
number_threshold = 4
symbol_threshold = 0
```

#### Зміна процесу групування поведінки у fish

При використанні оболонки Fish, Starship стандартно підраховує **групи завдань** замість окремих ідентифікаторів процесів. Це запобігає надмірному підрахунку, коли конвеєр має кілька процесів, але тільки одну призупинену групу. Щоб повернутися до старого підрахунку на основі PID, додайте наступне до конфігурації оболонки:

```fish
set -g __starship_fish_use_job_groups "false"
```
