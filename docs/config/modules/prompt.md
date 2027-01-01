# Prompt

This is the list of prompt-wide configuration options.

### Options

| Option            | Default                        | Description                                                                                                                                                                      |
| ----------------- | ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `format`          | [link](#default-prompt-format) | Configure the format of the prompt.                                                                                                                                              |
| `right_format`    | `''`                           | See [Enable Right Prompt](/advanced-config/#enable-right-prompt)                                                                                                                 |
| `scan_timeout`    | `30`                           | Timeout for starship to scan files (in milliseconds).                                                                                                                            |
| `command_timeout` | `500`                          | Timeout for commands executed by starship (in milliseconds).                                                                                                                     |
| `add_newline`     | `true`                         | Inserts blank line between shell prompts.                                                                                                                                        |
| `palette`         | `''`                           | Sets which color palette from `palettes` to use.                                                                                                                                 |
| `palettes`        | `{}`                           | Collection of color palettes that assign [colors](/advanced-config/#style-strings) to user-defined names. Note that color palettes cannot reference their own color definitions. |
| `follow_symlinks` | `true`                         | Follows symlinks to check if they're directories; used in modules such as git.                                                                                                   |

> [!TIP]
> If you have symlinks to networked filesystems, consider setting
> `follow_symlinks` to `false`.

### Example

```toml
# ~/.config/starship.toml

# Use custom format
format = '''
[┌───────────────────>](bold green)
[│](bold green)$directory$rust$package
[└─>](bold green) '''

# Wait 10 milliseconds for starship to check files under the current directory.
scan_timeout = 10

# Disable the blank line at the start of the prompt
add_newline = false

# Set 'foo' as custom color palette
palette = 'foo'

# Define custom colors
[palettes.foo]
# Overwrite existing color
blue = '21'
# Define new color
mustard = '#af8700'
```

### Async {#async}

`starship prompt --stream` draws the prompt before slow modules finish, then redraws it as they do,
ending on what `starship prompt` prints. It is meant for shell integrations: it writes the main and
right prompts, each followed by a NUL, every time they change, and ends once nothing will change them
again or the shell stops reading. Pass `--redraws <count>` for a shell that can redraw only so many
times.

The prompt is never redrawn within a tenth of a second of the last time, so that it does not flash. Other
than that, redraws follow how long each module took for the previous prompt of the shell session, to
show everything as soon as possible, and wait no longer than the fallback for a module never measured.
With `enabled = false`, and for the last redraw `--redraws` allows, the prompt is drawn only once every
module has rendered, however long that takes.

While the prompt is shown, modules that go stale render again, and the prompt is redrawn if that
changes it, unless `--redraws` limits that: `time` as often as what it shows changes, `memory_usage` every five seconds, `battery` and
`localip` every thirty, and a `custom` module as often as its `refresh` option says. Each has a
`refresh` option to turn this off.

Warnings, such as those about the configuration, show above the prompt. Those reported after it is
first drawn are written only to the log.

These options belong to the `[async]` table:

| Option         | Default | Description                                                                                                        |
| -------------- | ------- | ------------------------------------------------------------------------------------------------------------------ |
| `enabled`      | `true`  | Draw the prompt while modules still render. Set to `false` to draw it once every module has.                       |
| `refresh`      | `true`  | Keep modules that go stale current while the prompt is shown.                                                      |
| `bus.adaptive` | `true`  | Plan redraws from how long modules took before. Set to `false` to wait for every module as for one never measured. |
| `bus.fallback` | `50`    | How long a draw waits for modules still rendering at most, in milliseconds.                                        |

```toml
# ~/.config/starship.toml

[async]
refresh = false

# Show whatever is ready after 20 milliseconds
[async.bus]
fallback = 20
```

### Default Prompt Format {#default-prompt-format}

The default `format` is used to define the format of the prompt, if empty or no `format` is provided. The default is as shown:

```toml
format = '$all'

# Which is equivalent to
format = """
$username\
$hostname\
$localip\
$shlvl\
$singularity\
$kubernetes\
$nats\
$directory\
$vcsh\
$fossil_branch\
$fossil_metrics\
$git_branch\
$git_commit\
$git_state\
$git_metrics\
$git_status\
$hg_branch\
$hg_state\
$pijul_channel\
$docker_context\
$package\
$bun\
$c\
$cmake\
$cobol\
$cpp\
$daml\
$dart\
$deno\
$dotnet\
$elixir\
$elm\
$erlang\
$fennel\
$fortran\
$gleam\
$golang\
$gradle\
$haskell\
$haxe\
$helm\
$java\
$julia\
$kotlin\
$lua\
$maven\
$mojo\
$nim\
$nodejs\
$ocaml\
$odin\
$opa\
$perl\
$php\
$pulumi\
$purescript\
$python\
$quarto\
$raku\
$rlang\
$red\
$ruby\
$rust\
$scala\
$solidity\
$swift\
$terraform\
$typst\
$vlang\
$vagrant\
$xmake\
$zig\
$buf\
$guix_shell\
$nix_shell\
$conda\
$pixi\
$meson\
$spack\
$memory_usage\
$aws\
$gcloud\
$openstack\
$azure\
$scaleway\
$direnv\
$env_var\
$mise\
$crystal\
$custom\
$sudo\
$cmd_duration\
$line_break\
$jobs\
$battery\
$time\
$status\
$container\
$netns\
$os\
$shell\
$character"""
```

If you just want to extend the default format, you can use `$all`;
modules you explicitly add to the format will not be duplicated. Eg.

```toml
# Move the directory to the second line
format = '$all$directory$character'
```
