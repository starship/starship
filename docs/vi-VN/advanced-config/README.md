# Cấu hình nâng cao

While Starship is a versatile shell, sometimes you need to do more than edit
`starship.toml` to get it to do certain things. Tài liệu này sẽ mô tả chi tiết các tùy chỉnh nâng cao trong starship.

> [!WARNING] The configurations in this section are subject to change in future releases of Starship.

## TransientPrompt trong PowerShell

Có thể thay thế những prompt đã được in trước đó bằng một chuỗi tùy chỉnh. Điều này hữu ích trong các trường hợp không phải lúc nào cũng cần đến toàn bộ thông tin trong prompt. To enable
this, run `Enable-TransientPrompt` in the shell session. To make it permanent, put
this statement in your `$PROFILE`. Transience can be disabled on-the-fly with
`Disable-TransientPrompt`.

Theo mặc định, phần bên trái của input được thay thế bằng `>`. To customize this,
define a new function called `Invoke-Starship-TransientFunction`. For example, to
display Starship's `character` module here, you would do

```powershell
function Invoke-Starship-TransientFunction {
  &starship module character
}

starship init powershell | Out-String | Invoke-Expression

Enable-TransientPrompt
```

## TransientPrompt và TransientRightPrompt trong Cmd

Clink cho phép bạn thay thế prompt đã hiển thị trước đó bằng các chuỗi tùy chỉnh. Điều này hữu ích trong các trường hợp không phải lúc nào cũng cần đến toàn bộ thông tin trong prompt. To enable
this, run `clink set prompt.transient <value>` where \<value\> can be one of:

- `always`: always replace the previous prompt
- `same_dir`: replace the previous prompt only if the working directory is same
- `off`: do not replace the prompt (i.e. turn off transience)

Bạn chỉ cần thực hiện việc này một lần. Make the following changes to your `starship.lua`
to customize what gets displayed on the left and on the right:

- Theo mặc định, phần bên trái của input được thay thế bằng `>`. To customize this,
  define a new function called `starship_transient_prompt_func`. This function
  receives the current prompt as a string that you can utilize. For example, to
  display Starship's `character` module here, you would do

```lua
function starship_transient_prompt_func(prompt)
  return io.popen("starship module character"
    .." --keymap="..rl.getvariable('keymap')
  ):read("*a")
end
load(io.popen('starship init cmd'):read("*a"))()
```

- Theo mặc định, phía bên phải của input bị bỏ trống. To customize this, define a new
  function called `starship_transient_rprompt_func`. This function receives the
  current prompt as a string that you can utilize. For example, to display
  the time at which the last command was started here, you would do

```lua
function starship_transient_rprompt_func(prompt)
  return io.popen("starship module time"):read("*a")
end
load(io.popen('starship init cmd'):read("*a"))()
```

## TransientPrompt và TransientRightPrompt trong Fish

Có thể thay thế những prompt đã được in trước đó bằng một chuỗi tùy chỉnh. Điều này hữu ích trong các trường hợp không phải lúc nào cũng cần đến toàn bộ thông tin trong prompt. To enable
this, run `enable_transience` in the shell session. To make it permanent, put
this statement in your `~/.config/fish/config.fish`. Transience can be disabled on-the-fly with
`disable_transience`.

Note that in case of Fish, the transient prompt is only printed if the commandline is non-empty, and syntactically correct.

- By default, the left side of input gets replaced with a bold-green `❯`. To customize this,
  define a new function called `starship_transient_prompt_func`. For example, to
  display Starship's `character` module here, you would do

```fish
function starship_transient_prompt_func
  starship module character
end
starship init fish | source
enable_transience
```

- Theo mặc định, phía bên phải của input bị bỏ trống. To customize this, define a new
  function called `starship_transient_rprompt_func`. For example, to display
  the time at which the last command was started here, you would do

```fish
function starship_transient_rprompt_func
  starship module time
end
starship init fish | source
enable_transience
```

## TransientPrompt và TransientRightPrompt trong Bash

The [Ble.sh](https://github.com/akinomyoga/ble.sh) framework at v0.4 or higher allows you to replace
the previous-printed prompt with custom strings. Điều này hữu ích trong các trường hợp không phải lúc nào cũng cần đến toàn bộ thông tin trong prompt. To enable this, put this in `~/.bashrc`
`bleopt prompt_ps1_transient=<value>`:

The \<value\> here is a colon-separated list of `always`, `same-dir` and `trim`.
When `prompt_ps1_final` is empty and the option `prompt_ps1_transient` has a non-empty \<value\>,
the prompt specified by `PS1` is erased on leaving the current command line.
If \<value\> contains a field `trim`, only the last line of multiline `PS1` is
preserved and the other lines are erased. Otherwise, the command line will be
redrawn as if `PS1=` is specified. When a field `same-dir` is contained in
\<value\> and the current working directory is different from the final directory of
the previous command line, this option `prompt_ps1_transient` is ignored.

Make the following changes to your `~/.blerc` (or in `~/.config/blesh/init.sh`) to customize what gets displayed on the left and on the right:

- To customize what the left side of input gets replaced with, configure the
  `prompt_ps1_final` Ble.sh option. For example, to display Starship's `character`
  module here, you would do

```bash
bleopt prompt_ps1_final='$(starship module character)'
```

- To customize what the right side of input gets replaced with, configure the
  `prompt_rps1_final` Ble.sh option. For example, to display
  the time at which the last command was started here, you would do

```bash
bleopt prompt_rps1_final='$(starship module time)'
```

## Các lệnh tùy chỉnh trước prompt và trước khi thực thi trong Cmd

Clink cung cấp các API cực kỳ linh hoạt để thực thi các lệnh trước khi hiển thị prompt (pre-prompt) và trước khi thực thi lệnh (pre-exec) trong shell Cmd. Việc sử dụng nó với Starship khá đơn giản. Make the following changes
to your `starship.lua` file as per your requirements:

- To run a custom function right before the prompt is drawn, define a new
  function called `starship_preprompt_user_func`. This function receives
  the current prompt as a string that you can utilize. For example, to
  draw a rocket before the prompt, you would do

```lua
function starship_preprompt_user_func(prompt)
  print("🚀")
end

load(io.popen('starship init cmd'):read("*a"))()
```

- To run a custom function right before a command is executed, define a new
  function called `starship_precmd_user_func`. This function receives
  the current commandline as a string that you can utilize. For example, to
  print the command that's about to be executed, you would do

```lua
function starship_precmd_user_func(line)
  print("Executing: "..line)
end

load(io.popen('starship init cmd'):read("*a"))()
```

## Tùy chỉnh các hàm được thực thi trước prompt và các lệnh Linux mặc định của bash shell

Bash không có một preexec/precmd framework chính thống giống như các shell khác.
Because of this, it is difficult to provide fully customizable hooks in `bash`.
Tuy nhiên, Starship cho phép bạn viết các hàm riêng của bạn để tùy biến việc render prompt:

- To run a custom function right before the prompt is drawn, define a new
  function and then assign its name to `starship_precmd_user_func`. For example,
  to draw a rocket before the prompt, you would do

```bash
function blastoff(){
    echo "🚀"
}
starship_precmd_user_func="blastoff"
```

- To run a custom function right before a command runs, you can use the
  [`DEBUG` trap mechanism](https://jichu4n.com/posts/debug-trap-and-prompt_command-in-bash/).
  However, you **must** trap the DEBUG signal _before_ initializing Starship!
  Starship can preserve the value of the DEBUG trap, but if the trap is overwritten
  after starship starts up, some functionality will break.

```bash
function blastoff(){
    echo "🚀"
}
trap blastoff DEBUG     # Bẫy DEBUG *trước* running starship
set -o functrace
eval "$(starship init bash)"
set +o functrace
```

## Các lệnh tùy chỉnh chạy trước prompt và trước khi thực thi trong PowerShell

PowerShell không có cơ chế preexec/precmd chính thức như hầu hết các shell khác.
Because of this, it is difficult to provide fully customizable hooks in `powershell`.
Tuy nhiên, Starship cho phép bạn viết các hàm riêng của bạn để tùy biến việc render prompt:

Create a function named `Invoke-Starship-PreCommand`

```powershell
function Invoke-Starship-PreCommand {
    $host.ui.Write("🚀")
}
```

## Thay đổi tên gọi trên cửa sổ của chương trình terminal

Một vài shell có khả năng tự động thay đổi tên hiển thị (chẳng hạn như tên của thư mục hiện thời) trên cửa số của trình mô phỏng terminal. Fish shell mặc định thực hiện thay đổi này.
Starship does not do this, but it's fairly straightforward to add this
functionality to `bash`, `zsh`, `cmd` or `powershell`.

Đầu tiên, ta cần định nghĩa một hàm thay đổi tiêu đề cửa sổ (dùng chung cho cả bash và zsh):

```bash
function set_win_title(){
    echo -ne "\033]0; YOUR_WINDOW_TITLE_HERE \007"
}
```

Ta có thể sử dụng biến số để tuỳ chỉnh tên hiển thị này (`$USER`, `$HOSTNAME`, và `$PWD` là những biến số thường được dùng).

Với `bash` shell, set precmd của starship bằng tên của hàm này:

```bash
starship_precmd_user_func="set_win_title"
```

Với `zsh` shell, thêm hàm này vào mảng `precmd_functions`:

```bash
precmd_functions+=(set_win_title)
```

Nếu ta hài lòng với các tùy biến đã được thiết lập, thêm những dòng sau vào cấu hình shell (`~/.bashrc` hoặc `~/.zshrc`) để thực thi chúng mỗi khi ta khởi tạo một shell mới.

Ví dụ, nếu ta muốn hiển thị đường dẫn thư mục hiện tại trong tiêu đề của một terminal tab, thêm đoạn code sau vào `~/.bashrc` hoặc `~/.zshrc`:

```bash
function set_win_title(){
    echo -ne "\033]0; $(basename "$PWD") \007"
}
starship_precmd_user_func="set_win_title"
```

For Cmd, you can change the window title using the `starship_preprompt_user_func` function.

```lua
function starship_preprompt_user_func(prompt)
  console.settitle(os.getenv('USERNAME').."@"..os.getenv('COMPUTERNAME')..": "..os.getcwd())
end

load(io.popen('starship init cmd'):read("*a"))()
```

You can also set a similar output with PowerShell by creating a function named `Invoke-Starship-PreCommand`.

```powershell
# edit $PROFILE
function Invoke-Starship-PreCommand {
  $host.ui.RawUI.WindowTitle = "$env:USERNAME@$env:COMPUTERNAME`: $pwd `a"
}

starship init powershell | Out-String | Invoke-Expression
```

## Enable Right Prompt {#enable-right-prompt}

Một số shell hỗ trợ prompt bên phải, render trên cùng một dòng với input. Starship can
set the content of the right prompt using the `right_format` option. Any module that can be used
in `format` is also supported in `right_format`. The `$all` variable will only contain modules
not explicitly used in either `format` or `right_format`.

Lưu ý: Prompt bên phải là một dòng duy nhất nằm ngay sau vị trí input. To right align modules above
the input line in a multi-line prompt, see the [`fill` module](../config/#fill).

`right_format` is currently supported for the following shells: elvish, fish, zsh, xonsh, cmd, nushell, bash.

Note: Either the [Ble.sh](https://github.com/akinomyoga/ble.sh) framework (v0.4 or higher) or [Flyline](https://github.com/HalFrgrd/Flyline) (v1.7.1 or higher) should be installed in order to use right prompt in bash.

### Ví dụ

```toml
# ~/.config/starship.toml

# Một prompt tối giản bên trái
format = """$character"""

# di chuyển phần còn lại của prompt sang bên phải
right_format = """$all"""
```

Tạo ra một prompt như sau:

```
▶                                   starship on  rprompt [!] is 📦 v0.57.0 via 🦀 v1.54.0 took 17s
```

When using `zsh` (v5.0.5+), the shell adds a default trailing space to the right prompt. This can cause alignment issues specifically when using the Starship `$fill` module. To remove this gap, add the following to your `.zshrc`:

```zsh
ZLE_RPROMPT_INDENT=0
```

## Prompt Tiếp Nối

Một số shell hỗ trợ prompt tiếp nối (Continuation Prompt) bên cạnh prompt thông thường. Prompt này sẽ render thay cho prompt thông thường khi người dùng nhập một câu lệnh chưa hoàn chỉnh (chẳng hạn như chỉ có một dấu ngoặc đơn mở hoặc dấu ngoặc kép).

Starship can set the continuation prompt using the `continuation_prompt` option. The default prompt is `'[∙](bright-black) '`.

Note: `continuation_prompt` should be set to a literal string without any variables.

Lưu ý: Prompt tiếp nối chỉ khả dụng trong các shell sau:

- `bash`
- `zsh`
- `PowerShell`
- `nushell`

### Ví dụ

```toml
# ~/.config/starship.toml

# Một prompt tiếp nối hiển thị hai mũi tên đã được tô
continuation_prompt = '▶▶ '
```

## Thanh trạng thái cho Claude Code

Starship hỗ trợ hiển thị thanh trạng thái tùy chỉnh khi chạy trong Claude Code, CLI của Anthropic dùng để lập trình tương tác với Claude. Thanh trạng thái này cung cấp thông tin theo thời gian thực về session Claude của bạn, bao gồm mô hình đang được sử dụng, mức độ sử dụng cửa sổ ngữ cảnh (context window) và chi phí của session.

For more information about the Claude Code statusline feature, see the [Claude Code statusline documentation](https://code.claude.com/docs/en/statusline).

### Cài đặt

Để sử dụng Starship làm thanh trạng thái cho Claude Code:

1. Run `/statusline` in Claude Code and ask it to configure Starship, or manually add the following to your `.claude/settings.json`:

```json
{
  "statusLine": {
    "type": "command",
    "command": "starship statusline claude-code"
  }
}
```

2. Customize the statusline appearance in your `~/.config/starship.toml` (see [Configuration](#configuration) below)

### Tổng quan

When invoked with `starship statusline claude-code`, Starship receives Claude Code session data via stdin and renders a statusline using a dedicated profile named `claude-code`.

Profile bao gồm ba mô-đun chuyên biệt:

- `claude_model`: Displays the current Claude model being used
- `claude_context`: Shows context window usage with a visual gauge
- `claude_cost`: Displays session cost and statistics

Định dạng profile mặc định là:

```toml
[profiles]
claude-code = "$claude_model$git_branch$claude_context$claude_cost"
```

### Configuration {#configuration}

You can customize the Claude Code statusline by modifying the `claude-code` profile and individual module configurations in your `~/.config/starship.toml`:

```toml
# ~/.config/starship.toml

# Tùy chỉnh profile claude-code
[profiles]
claude-code = "$claude_model$claude_context$claude_cost"

# Cấu hình các mô-đun riêng lẻ
[claude_model]
format = "[$symbol$model]($style) "
symbol = "🤖 "
style = "bold blue"

[claude_context]
format = "[$gauge $percentage]($style) "
gauge_width = 10

[claude_cost]
format = "[$symbol$cost]($style) "
symbol = "💰 "
```

### Mô hình Claude

The `claude_model` module displays the current Claude model being used in the session.

#### Các biến

| Biến            | Ví dụ                        | Mô tả                                                                                                                                                            |
| --------------- | ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `format`        | `'[$symbol$model]($style) '` | Định dạng cho module.                                                                                                                            |
| `symbol`        | `'🤖 '`                      | Biểu tượng hiển thị trước tên mô hình                                                                                                                            |
| `style`         | `'bold blue'`                | Giá trị ghi đè tuỳ chọn `symbol`                                                                                                                                 |
| `model_aliases` | `{}`                         | Ánh xạ các ID mô hình hoặc tên hiển thị sang các bí danh (alias) ngắn gọn hơn Kiểm tra ID trước, sau đó mới đến tên hiển thị. |
| `disabled`      | `false`                      | Disables the `claude_model` module.                                                                                                              |

#### Các biến

| Biến                          | Ví dụ               | Mô tả                                   |
| ----------------------------- | ------------------- | --------------------------------------- |
| model                         | `Claude 3.5 Sonnet` | Tên hiển thị của mô hình hiện tại       |
| model_id | `claude-3-5-sonnet` | ID của mô hình                          |
| effort                        | `high`              | The reasoning effort level, if reported |
| symbol                        |                     | Giá trị ghi đè của `style`              |
| style\*                       |                     | Giá trị ghi đè của `style`              |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

#### Các ví dụ

```toml
# ~/.config/starship.toml

# Cấu hình cơ bản
[claude_model]
format = "on [$symbol$model]($style) "
symbol = "🧠 "
style = "bold cyan"

# Sử dụng alias mô hình cho các tên mô hình dành riêng cho nhà cung cấp
# Bạn có thể đặt alias theo ID mô hình hoặc tên hiển thị [claude_model.model_aliases]
# Đặt alias theo ID mô hình của nhà cung cấp (ví dụ: AWS Bedrock)
"global.anthropic.claude-sonnet-4-5-20250929-v1:0" = "Sonnet 4.5"
# Đặt alias theo tên hiển thị
"Claude Sonnet 4.5 (Vendor Proxy)" = "Sonnet"
```

### Claude Context

The `claude_context` module displays context window usage as a percentage and visual gauge. Kiểu dáng tự động thay đổi dựa trên các ngưỡng có thể cấu hình.

#### Các tuỳ chọn

| Tuỳ chọn               | Mặc định                          | Mô tả                                                                              |
| ---------------------- | --------------------------------- | ---------------------------------------------------------------------------------- |
| `format`               | `'[$gauge $percentage]($style) '` | Định dạng cho module.                                              |
| `symbol`               | `''`                              | Biểu tượng hiển thị trước thước đo.                                |
| `gauge_width`          | `5`                               | Chiều rộng của thước đo tính bằng số ký tự.                        |
| `gauge_full_symbol`    | `'█'`                             | Ký hiệu được sử dụng cho các segment đã được lấp đầy của thước đo. |
| `gauge_partial_symbol` | `'▒'`                             | Ký hiệu được sử dụng cho các đoạn segment của thước đo.            |
| `gauge_empty_symbol`   | `'░'`                             | Ký hiệu được sử dụng cho các segment trống của thước đo.           |
| `hiển thị`             | [see below](#display)             | Cấu hình ngưỡng và kiểu dáng.                                      |
| `disabled`             | `false`                           | Disables the `claude_context` module.                              |

##### Hiển thị

The `display` option is an array of objects that define thresholds and styles for different usage levels. The module uses the style from the highest matching threshold or hides the module if `hidden` is `true`.

| Tuỳ chọn    | Mặc định     | Mô tả                                                            |
| ----------- | ------------ | ---------------------------------------------------------------- |
| `threshold` | `0.0`        | Tỷ lệ sử dụng cửa sổ ngữ cảnh tối thiểu để khớp với cấu hình này |
| `style`     | `bold green` | The value of `style` if this display configuration is matched    |
| `hidden`    | `false`      | Ẩn mô-đun này nếu cấu hình khớp.                 |

```toml
[[claude_context.display]]
threshold = 0
hidden = true

[[claude_context.display]]
threshold = 30
style = "bold green"

[[claude_context.display]]
threshold = 60
style = "bold yellow"

[[claude_context.display]]
threshold = 80
style = "bold red"
```

#### Các biến

| Biến                                                                                      | Ví dụ   | Mô tả                                            |
| ----------------------------------------------------------------------------------------- | ------- | ------------------------------------------------ |
| gauge                                                                                     | `██▒░░` | Visual minh họa việc sử dụng context             |
| percentage                                                                                | `65%`   | Tỷ lệ phần trăm sử dụng theo context             |
| input_tokens                                                         | `45.2k` | Tổng số token đầu vào trong cuộc hội thoại       |
| output_tokens                                                        | `12.3k` | Tổng số token đầu ra trong cuộc hội thoại        |
| curr_input_tokens                               | `5.1k`  | Các token đầu vào từ lệnh gọi API gần đây nhất   |
| curr_output_tokens                              | `1.2k`  | Các token đầu ra từ lệnh gọi API gần đây nhất    |
| curr_cache_creation_tokens | `1.5k`  | Cache các token tạo từ lệnh gọi API gần đây nhất |
| curr_cache_read_tokens     | `23.4k` | Cache các token đọc từ lệnh gọi API gần đây nhất |
| total_tokens                                                         | `200k`  | Tổng kích cỡ context window                      |
| symbol                                                                                    |         | Giá trị ghi đè của `style`                       |
| style\*                                                                                   |         | Phản ánh kiểu dáng từ ngưỡng hiển thị tương ứng  |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

#### Các ví dụ

**Màn hình tối giản chỉ hiển thị các chỉ số**

```toml
# ~/.config/starship.toml

[claude_context]
format = "[$gauge]($style) "
gauge_width = 10
```

**Thông tin chi tiết về token**

```toml
# ~/.config/starship.toml

[claude_context]
format = "[$percentage ($input_tokens in / $output_tokens out)]($style) "
```

**Các biểu tượng thước đo tùy chỉnh**

```toml
# ~/.config/starship.toml

[claude_context]
gauge_full_symbol = "▰"
gauge_partial_symbol = ""
gauge_empty_symbol = "▱"
gauge_width = 10
format = "[$gauge]($style) "
```

**Ngưỡng tùy chỉnh**

```toml
# ~/.config/starship.toml

[[claude_context.display]]
threshold = 0
style = "bold green"

[[claude_context.display]]
threshold = 50
style = "bold yellow"

[[claude_context.display]]
threshold = 75
style = "bold orange"

[[claude_context.display]]
threshold = 90
style = "bold red"
```

### Claude Cost

The `claude_cost` module displays the total cost of the current Claude Code session in USD. Like `claude_context`, it supports threshold-based styling.

#### Các tuỳ chọn

| Tuỳ chọn   | Mặc định                           | Mô tả                                              |
| ---------- | ---------------------------------- | -------------------------------------------------- |
| `format`   | `'[$symbol(\\$$cost)]($style) '` | Định dạng cho module.              |
| `symbol`   | `'💰 '`                            | Ký hiệu hiển thị trước chi phí.    |
| `hiển thị` | [see below](#display-1)            | Cấu hình ngưỡng và kiểu dáng.      |
| `disabled` | `false`                            | Disables the `claude_cost` module. |

##### Hiển thị

The `display` option is an array of objects that define cost thresholds and styles. The module uses the style from the highest matching threshold or hides the module if `hidden` is `true`.

| Tuỳ chọn    | Mặc định     | Mô tả                                                                         |
| ----------- | ------------ | ----------------------------------------------------------------------------- |
| `threshold` | `0.0`        | Chi phí tối thiểu (tính bằng USD) để đạt được cấu hình này |
| `style`     | `bold green` | The value of `style` if this display configuration is matched                 |
| `hidden`    | `false`      | Ẩn mô-đun này nếu cấu hình này khớp.                          |

**Cấu hình mặc định:**

```toml
[[claude_cost.display]]
threshold = 0.0
hidden = true

[[claude_cost.display]]
threshold = 1.0
style = "bold yellow"

[[claude_cost.display]]
threshold = 5.0
style = "bold red"
```

#### Các biến

| Biến                               | Ví dụ    | Mô tả                                                                                 |
| ---------------------------------- | -------- | ------------------------------------------------------------------------------------- |
| cost                               | `1.23`   | Tổng chi phí session (tính bằng USD, định dạng 2 chữ số thập phân) |
| duration                           | `1m 30s` | Tổng thời lượng session                                                               |
| api_duration  | `45s`    | Tổng thời gian gọi API                                                                |
| lines_added   | `1.2k`   | Tổng số dòng code được thêm vào                                                       |
| lines_removed | `500`    | Tổng số dòng code bị xóa                                                              |
| symbol                             |          | Giá trị ghi đè của `style`                                                            |
| style\*                            |          | Phản ánh kiểu dáng từ ngưỡng hiển thị tương ứng                                       |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

#### Các chuỗi kiểu

```toml
# ~/.config/starship.toml

# Cost with code change statistics
[claude_cost]
format = "[$symbol$cost (+$lines_added -$lines_removed)]($style) "

# Hide module until cost exceeds $0.10
[[claude_cost.display]]
threshold = 0.0
hidden = true

[[claude_cost.display]]
threshold = 0.10
style = "bold yellow"

[[claude_cost.display]]
threshold = 2.0
style = "bold red"
```

```toml
# ~/.config/starship.toml

# Show duration information
[claude_cost]
format = "[$symbol$cost ($duration)]($style) "
```

## Style Strings {#style-strings}

Chuỗi kiểu là một danh sách các từ, được phân cách bởi khoảng trắng. The words are not case sensitive (i.e. `bold` and `BoLd` are considered the same string). Mỗi từ có thể là một trong các từ sau:

- `bold`
- `italic`
- `underline`
- `dimmed`
- `inverted`
- `blink`
- `hidden`
- `strikethrough`
- `bg:<color>`
- `fg:<color>`
- `<color>`
- `none`

where `<color>` is a color specifier (discussed below). `fg:<color>` and `<color>` currently do the same thing, though this may change in the future.
`<color>` can also be set to `prev_fg` or `prev_bg` which evaluates to the previous item's foreground or background color respectively if available or `none` otherwise. In a `fill`, each symbol takes its colors from the symbol before it, so `fg:prev_bg bg:prev_fg` draws stripes.
`inverted` swaps the background and foreground colors. Thứ tự các từ trong chuỗi là không quan trọng.

The `none` token overrides all other tokens in a string if it is not part of a `bg:` specifier, so that e.g. `fg:red none fg:blue` will still create a string with no styling. `bg:none` sets the background to the default color so `fg:red bg:none` is equivalent to `red` or `fg:red` and `bg:green fg:red bg:none` is also equivalent to `fg:red` or `red`. It may become an error to use `none` in conjunction with other tokens in the future.

Nếu nhiều màu được quy định cho màu chữ/màu nền, cái cuối cùng trong chuỗi sẽ được ưu tiên.

- One of the standard terminal colors: `black`, `red`, `green`, `blue`,
  `yellow`, `purple`, `cyan`, `white`. You can optionally prefix these
  with `bright-` to get the bright version (e.g. `bright-white`).
- A `#` followed by a six-digit hexadecimal number. This specifies an
  [RGB color hex code](https://www.w3schools.com/colors/colors_hexadecimal.asp).
- Một số nằm giữa 0-255. This specifies an [8-bit ANSI Color Code](https://i.stack.imgur.com/KTSQa.png).

Nếu nhiều màu được quy định cho màu chữ/màu nền, cái cuối cùng trong chuỗi sẽ được ưu tiên.

Không phải mọi chuỗi kiểu dáng đều sẽ được hiển thị chính xác trên mọi terminal. Cụ thể, tồn tại những điểm khác biệt đặc thù đã biết sau đây:

- Many terminals disable support for `blink` by default.
- `hidden` is [not supported on iTerm](https://gitlab.com/gnachman/iterm2/-/issues/4564).
- `strikethrough` is not supported by the default macOS Terminal.app.
