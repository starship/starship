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

#### Các tuỳ chọn

| Tuỳ chọn        | Mặc định                     | Mô tả                                                                                                                         |
| --------------- | ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `format`        | `'[$symbol$model]($style) '` | Định dạng cho module.                                                                                                         |
| `symbol`        | `'🤖 '`                      | Biểu tượng hiển thị trước tên mô hình                                                                                         |
| `style`         | `'bold blue'`                | Kiểu cho module.                                                                                                              |
| `model_aliases` | `{}`                         | Ánh xạ các ID mô hình hoặc tên hiển thị sang các bí danh (alias) ngắn gọn hơn Kiểm tra ID trước, sau đó mới đến tên hiển thị. |
| `disabled`      | `false`                      | Disables the `ai_model` module.                                                                                               |

#### Các biến

| Biến     | Ví dụ               | Mô tả                                   |
| -------- | ------------------- | --------------------------------------- |
| model    | `Claude 3.5 Sonnet` | Tên hiển thị của mô hình hiện tại       |
| model_id | `claude-3-5-sonnet` | ID của mô hình                          |
| effort   | `high`              | The reasoning effort level, if reported |
| symbol   |                     | Giá trị ghi đè của `style`              |
| style\*  |                     | Giá trị ghi đè của `style`              |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

#### Các ví dụ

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

The `ai_context` module displays context window usage as a percentage and visual gauge during an AI coding assistant session. Kiểu dáng tự động thay đổi dựa trên các ngưỡng có thể cấu hình.

#### Các tuỳ chọn

| Tuỳ chọn               | Mặc định                          | Mô tả                                                              |
| ---------------------- | --------------------------------- | ------------------------------------------------------------------ |
| `format`               | `'[$gauge $percentage]($style) '` | Định dạng cho module.                                              |
| `symbol`               | `''`                              | Biểu tượng hiển thị trước thước đo.                                |
| `gauge_width`          | `5`                               | Chiều rộng của thước đo tính bằng số ký tự.                        |
| `gauge_full_symbol`    | `'█'`                             | Ký hiệu được sử dụng cho các segment đã được lấp đầy của thước đo. |
| `gauge_partial_symbol` | `'▒'`                             | Ký hiệu được sử dụng cho các đoạn segment của thước đo.            |
| `gauge_empty_symbol`   | `'░'`                             | Ký hiệu được sử dụng cho các segment trống của thước đo.           |
| `hiển thị`             | [see below](#ai-context-display)  | Cấu hình ngưỡng và kiểu dáng.                                      |
| `disabled`             | `false`                           | Disables the `ai_context` module.                                  |

##### Display {#ai-context-display}

The `display` option is an array of objects that define thresholds and styles for different usage levels. The module uses the style from the highest matching threshold or hides the module if `hidden` is `true`.

| Tuỳ chọn    | Mặc định     | Mô tả                                                                    |
| ----------- | ------------ | ------------------------------------------------------------------------ |
| `threshold` | `0.0`        | The minimum context window usage percentage to match this configuration. |
| `style`     | `bold green` | The value of `style` if this display configuration is matched.           |
| `hidden`    | `false`      | Ẩn mô-đun này nếu cấu hình này khớp.                                     |

**Cấu hình mặc định:**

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

#### Các biến

| Biến                       | Ví dụ   | Mô tả                                            |
| -------------------------- | ------- | ------------------------------------------------ |
| gauge                      | `██▒░░` | Visual minh họa việc sử dụng context             |
| percentage                 | `65%`   | Tỷ lệ phần trăm sử dụng theo context             |
| input_tokens               | `45.2k` | Tổng số token đầu vào trong cuộc hội thoại       |
| output_tokens              | `12.3k` | Tổng số token đầu ra trong cuộc hội thoại        |
| curr_input_tokens          | `5.1k`  | Các token đầu vào từ lệnh gọi API gần đây nhất   |
| curr_output_tokens         | `1.2k`  | Các token đầu ra từ lệnh gọi API gần đây nhất    |
| curr_cache_creation_tokens | `1.5k`  | Cache các token tạo từ lệnh gọi API gần đây nhất |
| curr_cache_read_tokens     | `23.4k` | Cache các token đọc từ lệnh gọi API gần đây nhất |
| total_tokens               | `200k`  | Tổng kích cỡ context window                      |
| symbol                     |         | Giá trị ghi đè của `style`                       |
| style\*                    |         | Phản ánh kiểu dáng từ ngưỡng hiển thị tương ứng  |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

#### Các ví dụ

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

#### Các tuỳ chọn

| Tuỳ chọn   | Mặc định                         | Mô tả                           |
| ---------- | -------------------------------- | ------------------------------- |
| `format`   | `'[$symbol(\\$$cost)]($style) '` | Định dạng cho module.           |
| `symbol`   | `'💰 '`                          | Ký hiệu hiển thị trước chi phí. |
| `hiển thị` | [see below](#ai-cost-display)    | Cấu hình ngưỡng và kiểu dáng.   |
| `disabled` | `false`                          | Disables the `ai_cost` module.  |

##### Display {#ai-cost-display}

The `display` option is an array of objects that define cost thresholds and styles. The module uses the style from the highest matching threshold or hides the module if `hidden` is `true`.

| Tuỳ chọn    | Mặc định     | Mô tả                                                          |
| ----------- | ------------ | -------------------------------------------------------------- |
| `threshold` | `0.0`        | Chi phí tối thiểu (tính bằng USD) để đạt được cấu hình này.    |
| `style`     | `bold green` | The value of `style` if this display configuration is matched. |
| `hidden`    | `false`      | Ẩn mô-đun này nếu cấu hình này khớp.                           |

**Cấu hình mặc định:**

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

#### Các biến

| Biến          | Ví dụ    | Mô tả                                                              |
| ------------- | -------- | ------------------------------------------------------------------ |
| cost          | `1.23`   | Tổng chi phí session (tính bằng USD, định dạng 2 chữ số thập phân) |
| duration      | `1m 30s` | Tổng thời lượng session                                            |
| api_duration  | `45s`    | Tổng thời gian gọi API                                             |
| lines_added   | `1.2k`   | Tổng số dòng code được thêm vào                                    |
| lines_removed | `500`    | Tổng số dòng code bị xóa                                           |
| symbol        |          | Giá trị ghi đè của `style`                                         |
| style\*       |          | Phản ánh kiểu dáng từ ngưỡng hiển thị tương ứng                    |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

#### Các ví dụ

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
