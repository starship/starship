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

#### Opções

| Opções          | Padrão                       | Descrição                                                                                                           |
| --------------- | ---------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `format`        | `'[$symbol$model]($style) '` | O formato do módulo.                                                                                                |
| `símbolo`       | `'🤖 '`                      | O símbolo mostrado antes do nome do modelo.                                                                         |
| `style`         | `'bold blue'`                | O estilo do módulo.                                                                                                 |
| `model_aliases` | `{}`                         | Mapa de IDs de modelo ou nomes de exibição para apelidos mais curtos. Verifica o ID primeiro, e então exibe o nome. |
| `disabled`      | `false`                      | Disables the `ai_model` module.                                                                                     |

#### Variáveis

| Variável | Exemplo             | Descrição                               |
| -------- | ------------------- | --------------------------------------- |
| model    | `Claude 3.5 Sonnet` | O nome de exibição do modelo atual      |
| model_id | `claude-3-5-sonnet` | O ID do modelo                          |
| effort   | `high`              | The reasoning effort level, if reported |
| symbol   |                     | Espelha o valor da opção `symbol`       |
| style\*  |                     | Espelha o valor da opção `style`        |

\*: Essa variável só pode ser usada como parte de uma string de estilo

#### Exemplos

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

#### Opções

| Opções                 | Padrão                             | Descrição                                          |
| ---------------------- | ---------------------------------- | -------------------------------------------------- |
| `format`               | `'[$gauge $percentage]($style) '`  | O formato do módulo.                               |
| `símbolo`              | `''`                               | The symbol shown before the gauge.                 |
| `gauge_width`          | `5`                                | The width of the gauge in characters.              |
| `gauge_full_symbol`    | `'█'`                              | The symbol used for filled segments of the gauge.  |
| `gauge_partial_symbol` | `'▒'`                              | The symbol used for partial segments of the gauge. |
| `gauge_empty_symbol`   | `'░'`                              | The symbol used for empty segments of the gauge.   |
| `display`              | [veja abaixo](#ai-context-display) | Threshold and style configurations.                |
| `disabled`             | `false`                            | Disables the `ai_context` module.                  |

##### Display {#ai-context-display}

The `display` option is an array of objects that define thresholds and styles for different usage levels. The module uses the style from the highest matching threshold or hides the module if `hidden` is `true`.

| Opções      | Padrão       | Descrição                                                                |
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

#### Variáveis

| Variável                   | Exemplo | Descrição                                             |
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
| symbol                     |         | Espelha o valor da opção `symbol`                     |
| style\*                    |         | Mirrors the style from the matching display threshold |

\*: Essa variável só pode ser usada como parte de uma string de estilo

#### Exemplos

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

#### Opções

| Opções     | Padrão                           | Descrição                           |
| ---------- | -------------------------------- | ----------------------------------- |
| `format`   | `'[$symbol(\\$$cost)]($style) '` | O formato do módulo.                |
| `símbolo`  | `'💰 '`                          | The symbol shown before the cost.   |
| `display`  | [veja abaixo](#ai-cost-display)  | Threshold and style configurations. |
| `disabled` | `false`                          | Disables the `ai_cost` module.      |

##### Display {#ai-cost-display}

The `display` option is an array of objects that define cost thresholds and styles. The module uses the style from the highest matching threshold or hides the module if `hidden` is `true`.

| Opções      | Padrão       | Descrição                                                      |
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

#### Variáveis

| Variável      | Exemplo  | Descrição                                             |
| ------------- | -------- | ----------------------------------------------------- |
| cost          | `1.23`   | Total session cost in USD (formatted to 2 decimals)   |
| duration      | `1m 30s` | Total session duration                                |
| api_duration  | `45s`    | Total API call duration                               |
| lines_added   | `1.2k`   | Total lines of code added                             |
| lines_removed | `500`    | Total lines of code removed                           |
| symbol        |          | Espelha o valor da opção `symbol`                     |
| style\*       |          | Mirrors the style from the matching display threshold |

\*: Essa variável só pode ser usada como parte de uma string de estilo

#### Exemplos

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
