# Statusline

> [!WARNING]
> The `starship statusline` integration and `ai_*` modules are experimental and subject to breaking changes as upstream statusline protocols evolve.

Starship can render a custom statusline for terminal applications and AI coding assistants via the `starship statusline` subcommand.

## AI Coding Assistants

AI coding CLIs pipe session JSON data (such as the active model, context window usage, and session cost) to `stdin` of a configured statusline command. Starship parses this payload and renders a statusline using dedicated AI modules alongside standard Starship modules like `$git_branch`.

### Claude Code

Add the following to your `~/.claude/settings.json` (or run `/statusline` in Claude Code):

```json
{
  "statusLine": {
    "type": "command",
    "command": "starship statusline claude-code"
  }
}
```

For more information, see the [Claude Code statusline documentation](https://code.claude.com/docs/en/statusline).

### GitHub Copilot CLI

Custom statuslines in GitHub Copilot CLI are experimental and require experimental features to be enabled. Add the following to your `~/.copilot/settings.json` (or `~/.copilot/config.json`):

```json
{
  "experimental": true,
  "statusLine": {
    "type": "command",
    "command": "starship statusline copilot"
  }
}
```

### Antigravity CLI

Add the following to your `~/.gemini/antigravity-cli/settings.json` (or run `/statusline` in `agy`):

```json
{
  "statusLine": {
    "type": "command",
    "command": "starship statusline antigravity"
  }
}
```

## Profiles & Customization

By default, all AI statusline providers use the built-in `ai-statusline` profile:

```toml
[profiles]
ai-statusline = "$ai_model$git_branch$ai_context$ai_cost"
```

Starship resolves which profile to render in the following order:

1. An explicit `--profile <name>` flag passed to `starship statusline <provider> --profile <name>`
2. A provider-specific profile in `[profiles]` matching the provider name (`claude-code`, `copilot`, or `antigravity`)
3. The `ai-statusline` profile in `[profiles]` (falling back to the built-in default above)

You can customize the shared `ai-statusline` profile, override a specific provider, and configure individual modules in `~/.config/starship.toml`:

```toml
# ~/.config/starship.toml

# Shared profile for all AI statusline providers
[profiles]
ai-statusline = "$ai_model$git_branch$ai_context$ai_cost"

# Optional per-provider override
copilot = "$ai_model$ai_context"

[ai_model]
format = "[$symbol$model]($style) "
symbol = "🤖 "
style = "bold blue"

[ai_context]
format = "[$gauge $percentage]($style) "
gauge_width = 10

[ai_cost]
format = "[$symbol(\\$$cost)]($style) "
symbol = "💰 "
```

## AI Modules

The following modules are populated when running `starship statusline` with an AI provider and are not included in `$all` by default.

### `ai_model`

The `ai_model` module displays the current AI model (and optional reasoning effort level) being used in an AI coding assistant session.

#### Параметри

| Параметр        | Стандартно                   | Опис                                                                                                                       |
| --------------- | ---------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `format`        | `'[$symbol$model]($style) '` | Формат модуля.                                                                                                             |
| `символ`        | `'🤖 '`                      | Симовл, який показується перед назвою моделі.                                                                              |
| `style`         | `'bold blue'`                | Стиль модуля.                                                                                                              |
| `model_aliases` | `{}`                         | Звʼязує ідентифікатори моделей або їхні назви з коротшими псевдонімами. Спочатку перевіряється ідентифікатор, потім назва. |
| `disabled`      | `false`                      | Disables the `ai_model` module.                                                                                            |

#### Змінні

| Змінна   | Приклад             | Опис                                    |
| -------- | ------------------- | --------------------------------------- |
| model    | `Claude 3.5 Sonnet` | Імʼя поточної моделі                    |
| model_id | `claude-3-5-sonnet` | ID моделі                               |
| effort   | `high`              | The reasoning effort level, if reported |
| symbol   |                     | Віддзеркалює значення параметра `style` |
| style\*  |                     | Віддзеркалює значення параметра `style` |

\*: Ця змінна може бути використана лише як частина стилю рядка

#### Приклади

```toml
# ~/.config/starship.toml

# Basic customization
[ai_model]
format = "on [$symbol$model( \\($effort\\))]($style) "
symbol = "🧠 "
style = "bold cyan"

# Using model aliases for vendor-specific model names
# You can alias by model ID or display name
[ai_model.model_aliases]
# Alias by vendor model ID (e.g. AWS Bedrock)
"global.anthropic.claude-sonnet-4-5-20250929-v1:0" = "Sonnet 4.5"
# Alias by display name
"Claude Sonnet 4.5 (Vendor Proxy)" = "Sonnet"
```

### `ai_context`

The `ai_context` module displays context window usage as a percentage and visual gauge during an AI coding assistant session. Стиль автоматично змінюється на основі налаштованих порогів.

#### Параметри

| Параметр               | Стандартно                        | Опис                                                                        |
| ---------------------- | --------------------------------- | --------------------------------------------------------------------------- |
| `format`               | `'[$gauge $percentage]($style) '` | Формат модуля.                                                              |
| `символ`               | `''`                              | Символ, який показується перед індикатором.                                 |
| `gauge_width`          | `5`                               | Ширина індикатора в символах.                                               |
| `gauge_full_symbol`    | `'█'`                             | Символ, який використовується для заповнених сегментів індикатора.          |
| `gauge_partial_symbol` | `'▒'`                             | Символ, який використовується для частково заповнених сегментів індикатора. |
| `gauge_empty_symbol`   | `'░'`                             | Символ, який використовується для не заповнених сегментів індикатора.       |
| `display`              | [див нижче](#ai-context-display)  | Налаштування порогів та стилів.                                             |
| `disabled`             | `false`                           | Disables the `ai_context` module.                                           |

##### Display {#ai-context-display}

Параметр `display` — це масив об’єктів, які визначають порогові значення та стилі для різних рівнів використання. Модуль використовує стиль із найвищим порогом відповідності або приховує модуль, якщо `hidden` має значення `true`.

| Параметр    | Стандартно   | Опис                                                                     |
| ----------- | ------------ | ------------------------------------------------------------------------ |
| `threshold` | `0.0`        | The minimum context window usage percentage to match this configuration. |
| `style`     | `bold green` | Значення `style`, якщо ця конфігурація візуалізації має збіг.            |
| `hidden`    | `false`      | Приховати цей модуль, якщо він збігається з конфігурацією.               |

**Стандартні налаштування:**

```toml
[[ai_context.display]]
threshold = 0
hidden = true

[[ai_context.display]]
threshold = 30
style = "bold green"

[[ai_context.display]]
threshold = 60
style = "bold yellow"

[[ai_context.display]]
threshold = 80
style = "bold red"
```

#### Змінні

| Змінна                     | Приклад | Опис                                                                      |
| -------------------------- | ------- | ------------------------------------------------------------------------- |
| gauge                      | `██▒░░` | Візуальне представлення використання контексту                            |
| percentage                 | `65%`   | Використання контексту у відсотках                                        |
| input_tokens               | `45.2k` | Загальна кількість input-токенів, використаних у розмові                  |
| output_tokens              | `12.3k` | Загальна кількість output-токенів, використаних у розмові                 |
| curr_input_tokens          | `5.1k`  | Кількість input-токенів в останньому API-виклику                          |
| curr_output_tokens         | `1.2k`  | Кількість output-токенів в останньому API-виклику                         |
| curr_cache_creation_tokens | `1.5k`  | Кеш з токенів створення з останнього виклику API                          |
| curr_cache_read_tokens     | `23.4k` | Кеш з токенів читання з останнього виклику API                            |
| total_tokens               | `200k`  | Загальний розмір контекстного вікна                                       |
| symbol                     |         | Віддзеркалює значення параметра `style`                                   |
| style\*                    |         | Повторює стиль, що збігається з відповідним пороговим значення для показу |

\*: Ця змінна може бути використана лише як частина стилю рядка

#### Приклади

```toml
# ~/.config/starship.toml

# Minimal gauge-only display
[ai_context]
format = "[$gauge]($style) "
gauge_width = 10

# Custom thresholds
[[ai_context.display]]
threshold = 0
style = "bold green"

[[ai_context.display]]
threshold = 50
style = "bold yellow"

[[ai_context.display]]
threshold = 80
style = "bold red"
```

### `ai_cost`

The `ai_cost` module displays the total cost and session statistics of the current AI coding assistant session in USD. Like `ai_context`, it supports threshold-based styling.

#### Параметри

| Параметр   | Стандартно                       | Опис                                         |
| ---------- | -------------------------------- | -------------------------------------------- |
| `format`   | `'[$symbol(\\$$cost)]($style) '` | Формат модуля.                               |
| `символ`   | `'💰 '`                          | Символ, який показується перед сумою витрат. |
| `display`  | [див нижче](#ai-cost-display)    | Налаштування порогів та стилів.              |
| `disabled` | `false`                          | Disables the `ai_cost` module.               |

##### Display {#ai-cost-display}

Параметр `display` — це масив об\єктів, які визначають порогові значення та стилі для порогових значень витрат. Модуль використовує стиль із найвищим порогом відповідності або приховує модуль, якщо `hidden` має значення `true`.

| Параметр    | Стандартно   | Опис                                                          |
| ----------- | ------------ | ------------------------------------------------------------- |
| `threshold` | `0.0`        | Мінімальна вартість у доларах США для такої конфігурації.     |
| `style`     | `bold green` | Значення `style`, якщо ця конфігурація візуалізації має збіг. |
| `hidden`    | `false`      | Приховати цей модуль, якщо він збігається з конфігурацією.    |

**Стандартні налаштування:**

```toml
[[ai_cost.display]]
threshold = 0.0
hidden = true

[[ai_cost.display]]
threshold = 1.0
style = "bold yellow"

[[ai_cost.display]]
threshold = 5.0
style = "bold red"
```

#### Змінні

| Змінна        | Приклад  | Опис                                                                      |
| ------------- | -------- | ------------------------------------------------------------------------- |
| cost          | `1.23`   | Загальна вартість сесії у доларах (з центами)                             |
| duration      | `1m 30s` | Загальна тривалість сеансу                                                |
| api_duration  | `45s`    | Загальна тривалість API-виклику                                           |
| lines_added   | `1.2k`   | Загальна кількість доданих рядків коду                                    |
| lines_removed | `500`    | Загальна кількість вилучених рядків коду                                  |
| symbol        |          | Віддзеркалює значення параметра `style`                                   |
| style\*       |          | Повторює стиль, що збігається з відповідним пороговим значення для показу |

\*: Ця змінна може бути використана лише як частина стилю рядка

#### Приклади

```toml
# ~/.config/starship.toml

# Cost with code change statistics
[ai_cost]
format = "[$symbol(\\$$cost) (+$lines_added -$lines_removed)]($style) "

[[ai_cost.display]]
threshold = 0.0
hidden = true

[[ai_cost.display]]
threshold = 0.10
style = "bold yellow"

[[ai_cost.display]]
threshold = 2.0
style = "bold red"
```
