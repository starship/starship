# 配置

To get started configuring starship, create the following file: `~/.config/starship/config.toml` (or `$XDG_CONFIG_HOME/starship/config.toml` if `XDG_CONFIG_HOME` is set).

```sh
mkdir -p ~/.config/starship && touch ~/.config/starship/config.toml
```

Starship 的所有配置都在此  [TOML](https://github.com/toml-lang/toml) 文件内：

```toml
# 根据 schema 提供自动补全
"$schema" = 'https://starship.rs/config-schema.json'

# 在提示符之间插入空行
add_newline = true

# 将提示符中的 '❯' 替换为 '➜'
[character] # 此组件名称为 'character'
success_symbol = '[➜](bold green)' # 将 'success_symbol' 字段设置成颜色为 'bold green' 的 '➜'  

# 禁用 'package' 组件，将其隐藏
[package]
disabled = true
```

### 配置文件路径

Starship searches for its configuration file in the following order on all platforms (including Linux, macOS, and Windows):

1. `$STARSHIP_CONFIG` (if set, Starship will only use this path and will not fall back)
2. `$XDG_CONFIG_HOME/starship/config.toml` (if `XDG_CONFIG_HOME` is set to an absolute path), otherwise `~/.config/starship/config.toml`
3. `~/.config/starship.toml` (legacy fallback)

You can override the configuration file location with the `STARSHIP_CONFIG` environment variable:

```sh
export STARSHIP_CONFIG=~/example/non/default/path/starship.toml
```

在 PowerShell (Windows) 中，在 `$PROFILE` 中添加下面的代码行能达到同样的效果：

```powershell
$ENV:STARSHIP_CONFIG = "$HOME\example\non\default\path\starship.toml"
```

或者在 Cmd (Windows) 中，将以下内容添加到您的 `starship.lua`：

```lua
os.setenv('STARSHIP_CONFIG', 'C:\\Users\\user\\example\\non\\default\\path\\starship.toml')
```

### 日志

By default, starship logs warnings and errors into `$XDG_CACHE_HOME/starship/session_${STARSHIP_SESSION_KEY}.log` (if `XDG_CACHE_HOME` is set to an absolute path), or `~/.cache/starship/session_${STARSHIP_SESSION_KEY}.log` otherwise, on all platforms, where the session key corresponds to an instance of your terminal.
This, however, can be changed using the `STARSHIP_CACHE` environment variable:

```sh
export STARSHIP_CACHE=~/.starship/cache
```

在 PowerShell (Windows) 中，在 `$PROFILE` 中添加下面的代码行能达到同样的效果：

```powershell
$ENV:STARSHIP_CACHE = "$HOME\AppData\Local\Temp"
```

或者在 Cmd (Windows) 中，将下面的代码添加到 `starship.lua`：

```lua
os.setenv('STARSHIP_CACHE', 'C:\\Users\\user\\AppData\\Local\\Temp')
```

### 术语

**Module**: A component in the prompt giving information based on contextual information from your OS. 例如，如果您当前的目录是 Node.js 项目，“nodejs” 组件会显示当前安装在您电脑上的 Node.js 的版本。

**Variable**: Smaller sub-components that contain information provided by the module. 例如，“nodejs”组件里的“version”字段包含了现有 Node.js 的版本。

依惯例，大多组件都有一个带有默认终端颜色的前缀（例如“nodejs”的 `via`），以及一个空格作为后缀。

### 字符串

在 TOML 语法中，[字符串](https://toml.io/en/v1.0.0#string) 以 `'`、`"`、`'''`、或 `"""` 来表示。

以下 Starship 语法符号在样式字符串中具有特殊用途，必须转义才能以原字符显示： `$ [ ] ( )`。

| 符号    | 类型      | 备注        |
| ----- | ------- | --------- |
| `'`   | 字面字符串   | 较少转义      |
| `"`   | 字符串     | 较多转义      |
| `'''` | 多行字面字符串 | 较少转义      |
| `"""` | 多行字符串   | 较多转义，无视换行 |

例如：

```toml
# 字面字符串
format = '☺\☻ '

# 常规字符串
format = "☺\\☻ "

# 转义 Starship 符号
format = '\[\$\] '
```

需要换行时，请使用多行字符串。
For example, if you want to print a `$` symbol on a new line, the following values for `format` are equivalent:

```toml
# 使用字面字符串
format = '''

\$'''

# 使用多行字符串
format = """

\\$"""

# 使用基本字符串
format = "\n\\$"
```

使用多行字符串时，可以转义换行符以忽略换行，从而实现格式化。

```toml
format = """
line1\
line1\
line1
line2\
line2\
line2
"""
```

### Format Strings {#format-strings}

组件将根据格式字符串输出其中字段。
Most modules have an entry called `format` that configures the display format of the module.
格式设定内可以包含文本、字段以及文本组。

#### 这个字段的内容会显示在当前 AWS 配置信息之前。

A variable contains a `$` symbol followed by the name of the variable.
The name of a variable can only contain letters, numbers and `_`.

例如：

- 格式字符串 `'$version'` 仅包含字段 `version`。
- 格式字符串 `'$git_branch$git_commit'` 包含两个字段，`git_branch` 和 `git_commit`。
- 格式字符串 `'$git_branch $git_commit'` 包含两个字段，以一个空格分隔。

#### 文本组

一个文本组以两个括号部分组成：

The first part, which is enclosed in a `[]`, is a [format string](#format-strings).
你可以在当中添加文本、字段，甚至嵌套其他文本组。

In the second part, which is enclosed in a `()`, is a [style string](#style-strings). 用于指定第一部分括号中内容的样式。

例如：

- `'[on](red bold)'` 会以红色粗体输出字符串 `on`。
- `'[⌘ $version](bold green)'` 会以绿色粗体输出符号 `⌘` 以及字段 `version` 的内容。
- `'[a [b](red) c](green)'` 会输出 `a b c`，其中 `b` 为红色，`a` 与 `c` 为绿色。

#### Style Strings {#style-strings}

Starship 中的大多数组件允许您为其设置显示样式。 This is done with an entry (usually called `style`) which is a string specifying the configuration. 以下的例子给出了一些样式字符串并描述了它们的效果。 For details on the full syntax, consult the [advanced config guide](../advanced-config/).

- `'fg:green bg:blue'` 在蓝色背景上显示绿色文本
- `'bg:blue fg:bright-green'` 在蓝色背景上显示亮绿色文本
- `'bold fg:27'` 用 [ANSI颜色](https://i.stack.imgur.com/KTSQa.png) 27 设置粗体文本
- `'underline bg:#bf5700'` 在深橙色背景上显示带下划线文本
- `'bold italic fg:purple'` 设置粗体、斜体、紫色文本
- `''` 显式禁用所有样式

请注意，最终显示样式将由您的终端模拟器控制。例如，有的终端模拟器对于“bold”属性的文本是加亮颜色而不是加粗文字，有的颜色主题对“普通”和“明亮”两种属性的颜色使用相同的颜色值。此外，要显示斜体文本，也需要您的终端的支持。

#### 条件格式字符串

A conditional format string wrapped in `(` and `)` will not render if all variables inside are empty.

例如：

- `'(@$region)'`：如果字段 `region` 为 `None` 或空字符串，什么都不显示；否则显示 `@` 和 region 字段的值。
- `'(some text)'`：永远不会显示，因为括号里没有任何字段。
- When `$combined` is a shortcut for `\[$a$b\]`, `'($combined)'` will show nothing only if `$a` and `$b` are both `None`.
  This works the same as `'(\[$a$b\] )'`.

### 反向匹配

Many modules have `detect_extensions`, `detect_files`, and `detect_folders` variables. 这些变量接受用于匹配或不匹配的字符串。反向匹配指用于指定不匹配的字符串，以字符 '!' 开头。 The presence of _any_ negative indicator in the directory
will result in the module not being matched.

对于文件扩展名，文件名中第一个点后的内容和最后一个点后的内容会被分别匹配一次。 For example, `foo.bar.tar.gz` will be matched
against `bar.tar.gz` and `gz` in the `detect_extensions` variable. 文件名以点开头的文件则被视为没有扩展名。

实践中的例子，你可以这样来匹配 TypeScript，同时排除 MPEG 传输流文件：

```toml
detect_extensions = ['ts', '!video.ts', '!audio.ts']
```
