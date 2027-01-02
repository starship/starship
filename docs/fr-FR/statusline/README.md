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

#### Options

| Option          | Défaut                       | Description                                                                               |
| --------------- | ---------------------------- | ----------------------------------------------------------------------------------------- |
| `format`        | `'[$symbol$model]($style) '` | Format du module.                                                                         |
| `symbole`       | `'🤖 '`                      | The symbol shown before the model name.                                                   |
| `style`         | `'bold blue'`                | Le style pour le module.                                                                  |
| `model_aliases` | `{}`                         | Map of model IDs or display names to shorter aliases. Checks ID first, then display name. |
| `disabled`      | `false`                      | Disables the `ai_model` module.                                                           |

#### Variables

| Variable | Exemple             | Description                             |
| -------- | ------------------- | --------------------------------------- |
| model    | `Claude 3.5 Sonnet` | The display name of the current model   |
| model_id | `claude-3-5-sonnet` | The model ID                            |
| effort   | `high`              | The reasoning effort level, if reported |
| symbole  |                     | Reflète la valeur de l'option `symbol`  |
| style\*  |                     | Reflète la valeur de l'option `style`   |

\* : Cette variable ne peut être utilisée que comme partie d'un style

#### Exemples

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

The `ai_context` module displays context window usage as a percentage and visual gauge during an AI coding assistant session. The style automatically changes based on configurable thresholds.

#### Options

| Option                 | Défaut                               | Description                                        |
| ---------------------- | ------------------------------------ | -------------------------------------------------- |
| `format`               | `'[$gauge $percentage]($style) '`    | Format du module.                                  |
| `symbole`              | `''`                                 | The symbol shown before the gauge.                 |
| `gauge_width`          | `5`                                  | The width of the gauge in characters.              |
| `gauge_full_symbol`    | `'█'`                                | The symbol used for filled segments of the gauge.  |
| `gauge_partial_symbol` | `'▒'`                                | The symbol used for partial segments of the gauge. |
| `gauge_empty_symbol`   | `'░'`                                | The symbol used for empty segments of the gauge.   |
| `display`              | [voir plus bas](#ai-context-display) | Threshold and style configurations.                |
| `disabled`             | `false`                              | Disables the `ai_context` module.                  |

##### Display {#ai-context-display}

The `display` option is an array of objects that define thresholds and styles for different usage levels. The module uses the style from the highest matching threshold or hides the module if `hidden` is `true`.

| Option      | Défaut       | Description                                                              |
| ----------- | ------------ | ------------------------------------------------------------------------ |
| `threshold` | `0.0`        | The minimum context window usage percentage to match this configuration. |
| `style`     | `bold green` | The value of `style` if this display configuration is matched.           |
| `hidden`    | `false`      | Hide this module if this configuration is matched.                       |

**Default configuration:**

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

#### Variables

| Variable                   | Exemple | Description                                           |
| -------------------------- | ------- | ----------------------------------------------------- |
| gauge                      | `██▒░░` | Visual representation of context usage                |
| percentage                 | `65%`   | Context usage as a percentage                         |
| input_tokens               | `45.2k` | Total input tokens in conversation                    |
| output_tokens              | `12.3k` | Total output tokens in conversation                   |
| curr_input_tokens          | `5.1k`  | Input tokens from most recent API call                |
| curr_output_tokens         | `1.2k`  | Output tokens from most recent API call               |
| curr_cache_creation_tokens | `1.5k`  | Cache creation tokens from most recent API call       |
| curr_cache_read_tokens     | `23.4k` | Cache read tokens from most recent API call           |
| total_tokens               | `200k`  | Total context window size                             |
| symbole                    |         | Reflète la valeur de l'option `symbol`                |
| style\*                    |         | Mirrors the style from the matching display threshold |

\* : Cette variable ne peut être utilisée que comme partie d'un style

#### Exemples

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

#### Options

| Option     | Défaut                            | Description                         |
| ---------- | --------------------------------- | ----------------------------------- |
| `format`   | `'[$symbol(\\$$cost)]($style) '`  | Format du module.                   |
| `symbole`  | `'💰 '`                           | The symbol shown before the cost.   |
| `display`  | [voir plus bas](#ai-cost-display) | Threshold and style configurations. |
| `disabled` | `false`                           | Disables the `ai_cost` module.      |

##### Display {#ai-cost-display}

The `display` option is an array of objects that define cost thresholds and styles. The module uses the style from the highest matching threshold or hides the module if `hidden` is `true`.

| Option      | Défaut       | Description                                                    |
| ----------- | ------------ | -------------------------------------------------------------- |
| `threshold` | `0.0`        | The minimum cost in USD to match this configuration.           |
| `style`     | `bold green` | The value of `style` if this display configuration is matched. |
| `hidden`    | `false`      | Hide this module if this configuration is matched.             |

**Default configuration:**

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

#### Variables

| Variable      | Exemple  | Description                                           |
| ------------- | -------- | ----------------------------------------------------- |
| cost          | `1.23`   | Total session cost in USD (formatted to 2 decimals)   |
| duration      | `1m 30s` | Total session duration                                |
| api_duration  | `45s`    | Total API call duration                               |
| lines_added   | `1.2k`   | Total lines of code added                             |
| lines_removed | `500`    | Total lines of code removed                           |
| symbole       |          | Reflète la valeur de l'option `symbol`                |
| style\*       |          | Mirrors the style from the matching display threshold |

\* : Cette variable ne peut être utilisée que comme partie d'un style

#### Exemples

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
