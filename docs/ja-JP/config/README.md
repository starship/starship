# 設定

To get started configuring starship, create the following file: `~/.config/starship.toml`.

```sh
mkdir -p ~/.config && touch ~/.config/starship.toml
```

All configuration for starship is done in this [TOML](https://github.com/toml-lang/toml) file:

```toml
# エディターの補完を設定スキーマに合わせて取得
"$schema" = 'https://starship.rs/config-schema.json'

# シェルのプロンプトの間に空行を挿入する
add_newline = true

# 記号"❯"を記号"➜"に置き換える
[character] # 設定対象のモジュール名は 'character'
success_symbol = '[➜](bold green)' # セグメント 'success_symbol' を '➜' 配色 'bold green' (太字の緑色) に設定

# package モジュールを無効化してプロンプトから完全に非表示にする
[package]
disabled = true
```

### 設定ファイルの場所

You can change default configuration file location with `STARSHIP_CONFIG` environment variable:

```sh
export STARSHIP_CONFIG=~/example/non/default/path/starship.toml
```

Equivalently in PowerShell (Windows) would be adding this line to your `$PROFILE`:

```powershell
$ENV:STARSHIP_CONFIG = "$HOME\example\non\default\path\starship.toml"
```

Or for Cmd (Windows) would be adding this line to your `starship.lua`:

```lua
os.setenv('STARSHIP_CONFIG', 'C:\\Users\\user\\example\\non\\default\\path\\starship.toml')
```

### ロギング

By default starship logs warnings and errors into a file named `~/.cache/starship/session_${STARSHIP_SESSION_KEY}.log`, where the session key is corresponding to an instance of your terminal.
This, however can be changed using the `STARSHIP_CACHE` environment variable:

```sh
export STARSHIP_CACHE=~/.starship/cache
```

Equivalently in PowerShell (Windows) would be adding this line to your `$PROFILE`:

```powershell
$ENV:STARSHIP_CACHE = "$HOME\AppData\Local\Temp"
```

Or for Cmd (Windows) would be adding this line to your `starship.lua`:

```lua
os.setenv('STARSHIP_CACHE', 'C:\\Users\\user\\AppData\\Local\\Temp')
```

### 用語

**Module**: A component in the prompt giving information based on contextual information from your OS. 例えば、現在のディレクトリが Node.js のプロジェクトの場合、現在コンピュータにインストールされている Node.js のバージョンが表示されます。

**Variable**: Smaller sub-components that contain information provided by the module. 例えば、"nodejs" モジュールの "version" 変数には、Node.js の現在のバージョンが含まれています。

By convention, most modules have a prefix of default terminal color (e.g. `via` in "nodejs") and an empty space as a suffix.

### 文字列

In TOML syntax, [text values](https://toml.io/en/v1.0.0#string) are declared with `'`, `"`, `'''`, or `"""`.

これらのStarship記法の記号は文字列のフォーマットにおいて特別な用途があり、文字として表示するためにはエスケープしなければなりません: `$ [ ] ( )`.

| 記号    | 種類         | 備考                             |
| ----- | ---------- | ------------------------------ |
| `'`   | リテラル文字列    | 少ないエスケープ                       |
| `"`   | 文字列        | より多くのエスケープ                     |
| `'''` | 複数行リテラル文字列 | 少ないエスケープ                       |
| `"""` | 複数行文字列     | より多くのエスケープ。宣言内の改行はエスケープで無視できます |

例：

```toml
# リテラル文字列
format = '☺\☻ '

# 通常文字列
format = "☺\\☻ "

# Starship の特殊記号をエスケープ
format = '\[\$\] '
```

改行を指定したい場合、複数行宣言が使えます。
For example, if you want to print a `$` symbol on a new line, the following values for `format` are equivalent:

```toml
# リテラル文字列を用いる
format = '''

\$'''

# 複数行基本文字列を用いる
format = """

\\$"""

# 基本文字列を用いる
format = "\n\\$"
```

複数行基本文字列では、改行をエスケープすることで、実際の値に影響を与えずにソースコードを整形できます。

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

フォーマット文字列は、モジュールが出力するすべての変数に使われる書式です。
Most modules have an entry called `format` that configures the display format of the module.
テキスト、変数、およびテキストグループをフォーマット文字列で使用できます。

#### 変数

A variable contains a `$` symbol followed by the name of the variable.
The name of a variable can only contain letters, numbers and `_`.

例：

- `'$version'` is a format string with a variable named `version`.
- `'$git_branch$git_commit'` is a format string with two variables named `git_branch` and `git_commit`.
- `'$git_branch $git_commit'` has the two variables separated with a space.

#### テキストグループ

テキストグループは二つの異なる部分で構成されています。

The first part, which is enclosed in a `[]`, is a [format string](#format-strings).
テキスト、変数、または入れ子になったテキストグループを追加できます。

In the second part, which is enclosed in a `()`, is a [style string](#style-strings). これは、最初のフォーマット文字列のスタイルを設定するために使用できます。

例：

- `'[on](red bold)'` will print a string `on` with bold text colored red.
- `'[⌘ $version](bold green)'` will print a symbol `⌘` followed by the content of variable `version`, with bold text colored green.
- `'[a [b](red) c](green)'` will print `a b c` with `b` red, and `a` and `c` green.

#### Style Strings {#style-strings}

Starshipのほとんどのモジュールでは、表示スタイルを設定できます。 This is done with an entry (usually called `style`) which is a string specifying the configuration. スタイル文字列の例とその機能を次に示します。 For details on the full syntax, consult the [advanced config guide](../advanced-config/).

- `'fg:green bg:blue'` sets green text on a blue background
- `'bg:blue fg:bright-green'` sets bright green text on a blue background
- `'bold fg:27'` sets bold text with [ANSI color](https://i.stack.imgur.com/KTSQa.png) 27
- `'underline bg:#bf5700'` sets underlined text on a burnt orange background
- `'bold italic fg:purple'` sets bold italic purple text
- `''` explicitly disables all styling

スタイルの実際の見た目は、端末エミュレータによることに注意してください。たとえば、一部の端末エミュレータはテキストを太字にする代わりに色を明るくします。また、一部のカラーテーマは通常の色と明るい色と同じ値を使用します。また、斜体のテキストを取得するには、端末で斜体をサポートする必要があります。

#### 条件付きフォーマット設定

A conditional format string wrapped in `(` and `)` will not render if all variables inside are empty.

例：

- `'(@$region)'` will show nothing if the variable `region` is `None` or empty string, otherwise `@` followed by the value of region.
- `'(some text)'` will always show nothing since there are no variables wrapped in the braces.
- When `$combined` is a shortcut for `\[$a$b\]`, `'($combined)'` will show nothing only if `$a` and `$b` are both `None`.
  This works the same as `'(\[$a$b\] )'`.

### 否定的マッチング (Negative matching)

Many modules have `detect_extensions`, `detect_files`, and `detect_folders` variables. これらの変数には、一致文字列または除外文字列のリストを指定します。先頭に文字 '!' を指定することで、「否定的」な指定 (つまり除外する文字列) を設定できます。 The presence of _any_ negative indicator in the directory
will result in the module not being matched.

拡張子に対する一致 (detect_extensions) は、ファイル名の中の最後または最初のドットに続く文字列に対して行われます。 For example, `foo.bar.tar.gz` will be matched
against `bar.tar.gz` and `gz` in the `detect_extensions` variable. ドットで始まるファイル名は、拡張子が全くないと見なされます。

どのように動作するかの実例として、TypeScript と一致させたいが MPEGトランスポートストリームファイルを場外したい場合は以下のようにします。

```toml
detect_extensions = ['ts', '!video.ts', '!audio.ts']
```

## プロンプト

これは、プロンプト全体のオプションのリストです。

### オプション

| オプション             | デフォルト                          | 説明                                                                                                                                                   |
| ----------------- | ------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| `format`          | [link](#default-prompt-format) | プロンプトの形式を設定します。                                                                                                                                      |
| `right_format`    | `''`                           | See [Enable Right Prompt](../advanced-config/#enable-right-prompt)                                                                                   |
| `scan_timeout`    | `30`                           | ファイルをスキャンする際のタイムアウト時間 (milliseconds) です。                                                                                          |
| `command_timeout` | `500`                          | Starshipによって実行されたコマンドのタイムアウト時間 (milliseconds) です。                                                                                 |
| `add_newline`     | `true`                         | シェルプロンプトの間に空行を挿入します。                                                                                                                                 |
| `palette`         | `''`                           | Sets which color palette from `palettes` to use.                                                                                     |
| `palettes`        | `{}`                           | Collection of color palettes that assign [colors](../advanced-config/#style-strings) to user-defined names. ※配色で自身の色定義を参照することはできません。 |
| `follow_symlinks` | `true`                         | ディレクトリかどうかをチェックするためにシンボリックリンクをたどります。git などのモジュールで使われます。                                                                                              |

> [!TIP]
> If you have symlinks to networked filesystems, consider setting
> `follow_symlinks` to `false`.

### 設定例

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

### Default Prompt Format {#default-prompt-format}

The default `format` is used to define the format of the prompt, if empty or no `format` is provided. デフォルトは次のとおりです。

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
modules you explicitly add to the format will not be duplicated. 例:

```toml
# ディレクトリを2行目に移動
format = '$all$directory$character'
```

## AWS

The `aws` module shows the current AWS region and profile and an expiration timer when using temporary credentials.
The output of the module uses the `AWS_REGION`, `AWS_DEFAULT_REGION`, and `AWS_PROFILE` env vars and the `~/.aws/config` and `~/.aws/credentials` files as required.

The module will display a profile only if its credentials are present in `~/.aws/credentials` or if a `credential_process`, `sso_start_url`, or `sso_session` are defined in `~/.aws/config`. Alternatively, having any of the `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, or `AWS_SESSION_TOKEN` env vars defined will also suffice, as will the `AWS_CONTAINER_CREDENTIALS_FULL_URI` or `AWS_CONTAINER_CREDENTIALS_RELATIVE_URI` env var set by a credential server.
If the option `force_display` is set to `true`, all available information will be displayed even if no credentials per the conditions above are detected.

When using [aws-vault](https://github.com/99designs/aws-vault) the profile
is read from the `AWS_VAULT` env var and the credentials expiration date
is read from the `AWS_CREDENTIAL_EXPIRATION` or `AWS_SESSION_EXPIRATION` env var.
With `aws-vault exec --server` the profile is still read from `AWS_VAULT`,
and the module is displayed while the credential server is in use.

When using [awsu](https://github.com/kreuzwerker/awsu) the profile
is read from the `AWSU_PROFILE` env var.

When using [AWSume](https://awsu.me) the profile
is read from the `AWSUME_PROFILE` env var and the credentials expiration
date is read from the `AWSUME_EXPIRATION` env var.

When using [saml2aws](https://github.com/Versent/saml2aws) the expiration information obtained from `~/.aws/credentials`
falls back to the `x_security_token_expires` key.

When using [aws-sso-cli](https://github.com/synfinatic/aws-sso-cli) the profile
is read from the `AWS_SSO_PROFILE` env var.

### オプション

| オプション               | デフォルト                                                                 | 説明                                                                                                                          |
| ------------------- | --------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| `format`            | `'on [$symbol($profile )(\($region\) )(\[$duration\] )]($style)'` | module のフォーマットです。                                                                                                           |
| `記号`                | `'☁️  '`                                                              | 現在のAWSプロファイルを表示する前に表示される記号です。                                                                                               |
| `region_aliases`    | `{}`                                                                  | AWS名に加えて表示するリージョンのエイリアスです。                                                                                                  |
| `profile_aliases`   | `{}`                                                                  | AWS名に加えて表示するプロファイルのエイリアスです。                                                                                                 |
| `style`             | `'bold yellow'`                                                       | モジュールのスタイルです。                                                                                                               |
| `expiration_symbol` | `'X'`                                                                 | この記号は一時的な資格情報が有効期限切れの場合に表示されます。                                                                                             |
| `disabled`          | `false`                                                               | Disables the `AWS` module.                                                                                  |
| `force_display`     | `false`                                                               | If `true` displays info even if `credentials`, `credential_process` or `sso_start_url` have not been setup. |

### 変数

| 変数       | 設定例              | 説明                      |
| -------- | ---------------- | ----------------------- |
| region   | `ap-northeast-1` | 現在のAWSリージョン             |
| profile  | `astronauts`     | 現在のAWSプロファイル            |
| duration | `2h27m20s`       | 一時的な資格情報の有効期限           |
| symbol   |                  | オプション `symbol` の値をミラーする |
| style\*  |                  | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### すべてを表示

```toml
# ~/.config/starship.toml

[aws]
format = 'on [$symbol($profile )(\($region\) )]($style)'
style = 'bold blue'
symbol = '🅰 '
[aws.region_aliases]
ap-southeast-2 = 'au'
us-east-1 = 'va'
[aws.profile_aliases]
CompanyGroupFrobozzOnCallAccess = 'Frobozz'
```

#### リージョンを表示

```toml
# ~/.config/starship.toml

[aws]
format = 'on [$symbol$region]($style) '
style = 'bold blue'
symbol = '🅰 '
[aws.region_aliases]
ap-southeast-2 = 'au'
us-east-1 = 'va'
```

#### プロファイルを表示

```toml
# ~/.config/starship.toml

[aws]
format = 'on [$symbol$profile]($style) '
style = 'bold blue'
symbol = '🅰 '
[aws.profile_aliases]
Enterprise_Naming_Scheme-voidstars = 'void**'
```

## Azure

The `azure` module shows the current Azure Subscription. This is based on showing the name of the default subscription or the username, as defined in the `~/.azure/azureProfile.json` file.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| 変数                     | デフォルト                                    | 説明                                           |
| ---------------------- | ---------------------------------------- | -------------------------------------------- |
| `format`               | `'on [$symbol($subscription)]($style) '` | Azure module のフォーマットです。                      |
| `記号`                   | `'󰠅 '`                                  | フォーマットで使用される記号です。                            |
| `style`                | `'blue bold'`                            | フォーマットで使用されるスタイルです。                          |
| `disabled`             | `true`                                   | Disables the `azure` module. |
| `subscription_aliases` | `{}`                                     | Azure サブスクリプション名に加えて表示されるそれらのエイリアスの表。        |

### 設定例

#### サブスクリプション名を表示

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = 'on [$symbol($subscription)]($style) '
symbol = '󰠅 '
style = 'blue bold'
```

#### ユーザー名を表示

```toml
# ~/.config/starship.toml

[azure]
disabled = false
format = "on [$symbol($username)]($style) "
symbol = "󰠅 "
style = "blue bold"
```

#### サブスクリプション名のエイリアスを表示

```toml
# ~/.config/starship.toml

[azure.subscription_aliases]
very-long-subscription-name = 'vlsn'
```

## バッテリー

The `battery` module shows how charged the device's battery is and its current charging status.
モジュールは、デバイスのバッテリー残量が10％未満の場合にのみ表示されます。

### オプション

| オプション                | デフォルト                             | 説明                                                        |
| -------------------- | --------------------------------- | --------------------------------------------------------- |
| `full_symbol`        | `'󰁹 '`                           | バッテリーが満タンのときに表示される記号です。                                   |
| `charging_symbol`    | `'󰂄 '`                           | バッテリーの充電中に表示される記号です。                                      |
| `discharging_symbol` | `'󰂃 '`                           | バッテリーが放電しているときに表示される記号です。                                 |
| `unknown_symbol`     | `'󰂑 '`                           | バッテリー状態が不明なときに表示される記号です。                                  |
| `empty_symbol`       | `'󰂎 '`                           | バッテリーが空のときに表示される記号です。                                     |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused. |
| `format`             | `'[$symbol$percentage]($style) '` | module のフォーマットです。                                         |
| `display`            | [link](#battery-display)          | モジュールの閾値とスタイルを表示します。                                      |
| `disabled`           | `false`                           | Disables the `battery` module.            |

### 設定例

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

The `display` configuration option is used to define when the battery indicator should be shown (threshold), which symbol would be used (symbol), and what it would like (style).
If no `display` is provided. デフォルトは次のとおりです。

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

The default value for the `charging_symbol` and `discharging_symbol` option is respectively the value of `battery`'s `charging_symbol` and `discharging_symbol` option.

#### オプション

The `display` option is an array of the following table.

| オプション                | デフォルト        | 説明                                                                                                                        |
| -------------------- | ------------ | ------------------------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | バッテリーが表示される上限です。                                                                                                          |
| `style`              | `'red bold'` | displayオプションが使用されている場合のスタイルです。                                                                                            |
| `charging_symbol`    |              | Optional symbol displayed if display option is in use, defaults to battery's `charging_symbol` option.    |
| `discharging_symbol` |              | Optional symbol displayed if display option is in use, defaults to battery's `discharging_symbol` option. |

#### 設定例

```toml
[[battery.display]] # バッテリー容量が0～10%の時'bold red'(太字の赤)でdischarging_symbolを表示
threshold = 10
style = 'bold red'

[[battery.display]] # バッテリー容量が10～30%の時'bold yellow'(太字の黄)で記号💦を表示
threshold = 30
style = 'bold yellow'
discharging_symbol = '💦 '

# バッテリー容量が30%より大きい時、バッテリーインジケータは非表示
```

## Buf

The `buf` module shows the currently installed version of [Buf](https://buf.build). By default, the module is shown if the current directory contains a [`buf.yaml`](https://docs.buf.build/configuration/v1/buf-yaml), [`buf.gen.yaml`](https://docs.buf.build/configuration/v1/buf-gen-yaml), or [`buf.work.yaml`](https://docs.buf.build/configuration/v1/buf-work-yaml) configuration file.

### オプション

| オプション               | デフォルト                                           | 説明                                               |
| ------------------- | ----------------------------------------------- | ------------------------------------------------ |
| `format`            | `'with [$symbol($version )]($style)'`           | The format for the `buf` module. |
| `version_format`    | `'v${raw}'`                                     | バージョンのフォーマット。                                    |
| `記号`                | `'🐃 '`                                         | Bufのバージョンを表示する前に使用される記号です。                       |
| `detect_extensions` | `[]`                                            | どの拡張子がこのモジュールをアクティブにするか                          |
| `detect_files`      | `['buf.yaml', 'buf.gen.yaml', 'buf.work.yaml']` | どのファイル名がこのモジュールをアクティブにするか                        |
| `detect_folders`    | `[]`                                            | どのフォルダーがこのモジュールをアクティブにするか                        |
| `style`             | `'bold blue'`                                   | モジュールのスタイルです。                                    |
| `disabled`          | `false`                                         | Disables the `elixir` module.    |

### 変数

| 変数        | 設定例      | 説明                      |
| --------- | -------- | ----------------------- |
| `version` | `v1.0.0` | The version of `buf`    |
| `記号`      |          | オプション `symbol` の値をミラーする |
| `style`\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[buf]
symbol = '🦬 '
```

## Bun

The `bun` module shows the currently installed version of the [bun](https://bun.sh) JavaScript runtime.
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `bun.lock` file
- The current directory contains a `bun.lockb` file
- The current directory contains a `bunfig.toml` file

### オプション

| オプション               | デフォルト                                      | 説明                                                                                      |
| ------------------- | ------------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`       | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🥟 '`                                    | Bun のシンボルを表すフォーマット文字列                                                                   |
| `detect_extensions` | `[]`                                       | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                       | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold red'`                               | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                    | Disables the `bun` module.                                              |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v0.1.4` | The version of `bun`    |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### フォーマットの変更

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```

## C

The `c` module shows some information about your C compiler. By default
the module will be shown if the current directory contains a `.c` or `.h`
file.

### オプション

| オプション               | デフォルト                                                                         | 説明                                                                                      |
| ------------------- | ----------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                  | モジュールのフォーマット文字列。                                                                        |
| `version_format`    | `'v${raw}'`                                                                   | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'C '`                                                                        | コンパイラの詳細を表示する前に使用される記号です。                                                               |
| `detect_extensions` | `['c', 'h']`                                                                  | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                                                          | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                                                          | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `commands`          | `[ [ 'cc', '--version' ], [ 'gcc', '--version' ], [ 'clang', '--version' ] ]` | コンパイラを検出する方法                                                                            |
| `style`             | `'bold 149'`                                                                  | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                                                       | Disables the `c` module.                                                |

### 変数

| 変数      | 設定例                                    | 説明                      |
| ------- | -------------------------------------- | ----------------------- |
| name    | clang                                  | コンパイラ名                  |
| version | 13.0.0 | コンパイラのバージョン             |
| symbol  |                                        | オプション `symbol` の値をミラーする |
| style   |                                        | オプション `style` の値をミラーする  |

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycc', '--version']`. StarshipはSTDOUTから結果が得られるまで各コマンドを実行を試みます。

If a C compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### 設定例

```toml
# ~/.config/starship.toml

[c]
format = 'via [$name $version]($style)'
```

## CPP

The `cpp` module shows some information about your `C++` compiler. By default,
the module will be shown if the current directory contains a `.cpp`, `.hpp`, or other `C++`-related files.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                                                                            | 説明                                                                                      |
| ------------------- | -------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                     | モジュールのフォーマット文字列。                                                                        |
| `version_format`    | `'v${raw}'`                                                                      | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'C++ '`                                                                         | コンパイラの詳細を表示する前に使用される記号です。                                                               |
| `detect_extensions` | `['cpp', 'cc', 'cxx', 'c++', 'hpp', 'hh', 'hxx', 'h++', 'tcc']`                  | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                                                             | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                                                             | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `commands`          | `[ [ 'c++', '--version' ], [ 'g++', '--version' ], [ 'clang++', '--version' ] ]` | コンパイラを検出する方法                                                                            |
| `style`             | `'bold 149'`                                                                     | モジュールのスタイルです。                                                                           |
| `disabled`          | `true`                                                                           | Disables the `cpp` module.                                              |

### 変数

| 変数      | 設定例                                    | 説明                      |
| ------- | -------------------------------------- | ----------------------- |
| name    | clang++                                | コンパイラ名                  |
| version | 13.0.0 | コンパイラのバージョン             |
| symbol  |                                        | オプション `symbol` の値をミラーする |
| style   |                                        | オプション `style` の値をミラーする  |

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycpp', '--version']`. StarshipはSTDOUTから結果が得られるまで各コマンドを実行を試みます。

If a C++ compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### 設定例

```toml
# ~/.config/starship.toml

[cpp]
disabled = false
format = 'via [$name $version]($style)'
```

## 文字

The `character` module shows a character (usually an arrow) beside where the text
is entered in your terminal.

characterは、最後のコマンドが成功したかどうかを示します。表し方は下記の2つです。

- changing color (`red`/`green`)
- changing shape (`❯`/`✖`)

デフォルトでは、色だけが変更されます。 If you also want to change its shape take a
look at [this example](#with-custom-error-shape).

> [!WARNING]
> `vimcmd_symbol` is only supported in cmd, fish and zsh.
> `vimcmd_replace_one_symbol`, `vimcmd_replace_symbol`, and `vimcmd_visual_symbol`
> are only supported in fish due to [upstream issues with mode detection in zsh](https://github.com/starship/starship/issues/625#issuecomment-732454148).

### オプション

| オプション                       | デフォルト                | 説明                                                                                                      |
| --------------------------- | -------------------- | ------------------------------------------------------------------------------------------------------- |
| `format`                    | `'$symbol '`         | テキスト入力の前に使用されるフォーマット文字列。                                                                                |
| `success_symbol`            | `'[❯](bold green)'`  | 前のコマンドが成功した場合にテキスト入力の前に使用されるフォーマット文字列です。                                                                |
| `error_symbol`              | `'[❯](bold red)'`    | 前のコマンドが失敗した場合にテキスト入力の前に使用されるフォーマット文字列です。                                                                |
| `vimcmd_symbol`             | `'[❮](bold green)'`  | シェルがvimノーマルモードの場合にテキスト入力の前に使用されるフォーマット文字列です。                                                            |
| `vimcmd_replace_one_symbol` | `'[❮](bold purple)'` | The format string used before the text input if the shell is in vim `replace_one` mode. |
| `vimcmd_replace_symbol`     | `'[❮](bold purple)'` | シェルがvimの置換モードの場合にテキスト入力の前に使用されるフォーマット文字列です。                                                             |
| `vimcmd_visual_symbol`      | `'[❮](bold yellow)'` | シェルがvimビジュアルモードの場合にテキスト入力の前に使用されるフォーマット文字列です。                                                           |
| `disabled`                  | `false`              | Disables the `character` module.                                                        |

### 変数

| 変数     | 設定例 | 説明                                                                                                                       |
| ------ | --- | ------------------------------------------------------------------------------------------------------------------------ |
| symbol |     | A mirror of either `success_symbol`, `error_symbol`, `vimcmd_symbol` or `vimcmd_replace_one_symbol` etc. |

### 設定例

#### With custom error shape {#with-custom-error-shape}

```toml
# ~/.config/starship.toml

[character]
success_symbol = '[➜](bold green) '
error_symbol = '[✗](bold red) '
```

#### エラーの形状をカスタムしない

```toml
# ~/.config/starship.toml

[character]
success_symbol = '[➜](bold green) '
error_symbol = '[➜](bold red) '
```

#### vimの形状をカスタムする

```toml
# ~/.config/starship.toml

[character]
vimcmd_symbol = '[V](bold green) '
```

## CMake

The `cmake` module shows the currently installed version of [CMake](https://cmake.org/). デフォルトでは次のいずれかの条件が満たされると、モジュールがアクティブになります。

- The current directory contains a `CMakeLists.txt` file
- The current directory contains a `CMakeCache.txt` file

### オプション

| オプション               | デフォルト                                  | 説明                                                                                      |
| ------------------- | -------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`   | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                            | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'△ '`                                 | cmakeのバージョンの前に使用される記号                                                                   |
| `detect_extensions` | `[]`                                   | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['CMakeLists.txt', 'CMakeCache.txt']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                   | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold blue'`                          | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                | Disables the `cmake` module.                                            |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v3.17.3` | cmake のバージョン            |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

## COBOL / GNUCOBOL

The `cobol` module shows the currently installed version of COBOL.
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains any files ending in `.cob` or `.COB`
- The current directory contains any files ending in `.cbl` or `.CBL`

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `記号`                | `'⚙️ '`                              | COBOLのバージョンを表示する前に使用される記号です。                                                            |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold blue'`                        | モジュールのスタイルです。                                                                           |
| `detect_extensions` | `['cbl', 'cob', 'CBL', 'COB']`       | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `disabled`          | `false`                              | Disables the `cobol` module.                                            |

### 変数

| 変数      | 設定例        | 説明                      |
| ------- | ---------- | ----------------------- |
| version | `v3.1.2.0` | The version of `cobol`  |
| symbol  |            | オプション `symbol` の値をミラーする |
| style\* |            | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

## コマンド実行時間

The `cmd_duration` module shows how long the last command took to execute.
The module will be shown only if the command took longer than two seconds, or
the `min_time` config value, if it exists.

> [!WARNING]
> Do not hook the DEBUG trap in Bash
>
> If you are running Starship in `bash`, do not hook the `DEBUG` trap after running
> `eval $(starship init $0)`, or this module **will** break.

Bash users who need preexec-like functionality can use
[rcaloras's bash_preexec framework](https://github.com/rcaloras/bash-preexec).
Simply define the arrays `preexec_functions` and `precmd_functions` before
running `eval $(starship init $0)`, and then proceed as normal.

### オプション

| オプション                  | デフォルト                         | 説明                                                                                                                                                                                          |
| ---------------------- | ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `min_time`             | `2_000`                       | 実行時間を表示する最短期間（ミリ秒単位）です。                                                                                                                                                                     |
| `show_milliseconds`    | `false`                       | 実行時間の秒に加えてミリ秒を表示します。                                                                                                                                                                        |
| `duration_format`      | `'default'`                   | Duration rendering preset (`'default'`, `'legacy'`, `'clock'`) or a `[cmd_duration.duration_format]` table exposing `jiff`'s friendly formatter options. |
| `format`               | `'took [$duration]($style) '` | module のフォーマットです。                                                                                                                                                                           |
| `style`                | `'bold yellow'`               | モジュールのスタイルです。                                                                                                                                                                               |
| `disabled`             | `false`                       | Disables the `cmd_duration` module.                                                                                                                                         |
| `show_notifications`   | `false`                       | コマンドが完了したらデスクトップ通知を表示します。                                                                                                                                                                   |
| `min_time_to_notify`   | `45_000`                      | 通知を持続する最短期間 (ミリ秒単位) です。                                                                                                                                                  |
| `notification_timeout` |                               | 通知を表示する期間 (ミリ秒単位) です。もし設定されていない場合、通知のタイムアウトはデーモンによって決定されます。すべての通知デーモンがこのオプションを受け入れるわけではありません。                                                                            |

#### `duration_format` Presets

- `'default'`: Compact `jiff` friendly format with no spaces and zero-valued units omitted (e.g. `1m30s`, `1d`, `10s500ms`).
- `'legacy'`: Legacy Starship format that keeps intermediate and trailing zero units (e.g. `1d0h0m0s`, `10s0ms`).
- `'clock'`: Adaptive clock format: `MM:SS` under 1 hour (e.g. `01:30`), `HH:MM:SS` at 1 hour or more (e.g. `02:48:30`), with `.mmm` appended when `show_milliseconds = true`.

#### `[cmd_duration.duration_format]` Options

Instead of a preset name, `duration_format` can be a table exposing `jiff::fmt::friendly::SpanPrinter` and `jiff::SpanRound` options:

| オプション                    | デフォルト           | 説明                                                                                                                                                                                                                                                   |
| ------------------------ | --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `designator`             | `'compact'`     | Unit label style: `'verbose'`, `'short'`, `'compact'`, or `'human_time'`.                                                                                                                                            |
| `spacing`                | `'none'`        | Whitespace between units and designators: `'none'`, `'between_units'`, or `'between_units_and_designators'`.                                                                                                         |
| `direction`              | `'auto'`        | Sign/direction formatting: `'auto'`, `'sign'`, `'force_sign'`, or `'suffix'`.                                                                                                                                        |
| `comma_after_designator` | `false`         | Print a comma after each unit designator.                                                                                                                                                                                            |
| `hours_minutes_seconds`  | `false`         | Format hours, minutes, and seconds in `HH:MM:SS` style.                                                                                                                                                                              |
| `fractional`             |                 | Render a unit fractionally: `'hour'`, `'minute'`, `'second'`, `'millisecond'`, or `'microsecond'`.                                                                                                                   |
| `precision`              |                 | Fixed number of fractional digits (`0`–`9`) when `fractional` or `hours_minutes_seconds` is enabled.                                                                                                              |
| `padding`                |                 | Minimum digit width for unit values (zero-padded).                                                                                                                                                                |
| `zero_unit`              |                 | Unit to display when the duration is zero: `'week'`, `'day'`, `'hour'`, `'minute'`, `'second'`, or `'millisecond'`. Defaults to `smallest_unit` / `show_milliseconds`.                               |
| `largest_unit`           | `'day'`         | Largest unit to balance durations into: `'week'`, `'day'`, `'hour'`, `'minute'`, `'second'`, or `'millisecond'`.                                                                                                     |
| `smallest_unit`          |                 | Smallest unit to round to: `'week'`, `'day'`, `'hour'`, `'minute'`, `'second'`, or `'millisecond'`. Defaults to `'millisecond'` if `show_milliseconds` or `fractional` is set, otherwise `'second'`. |
| `round_mode`             | `'half_expand'` | Rounding mode: `'trunc'`, `'ceil'`, `'floor'`, `'expand'`, `'half_ceil'`, `'half_floor'`, `'half_trunc'`, `'half_expand'`, or `'half_even'`.                                                                         |

### 変数

| 変数       | 設定例      | 説明                     |
| -------- | -------- | ---------------------- |
| duration | `16m40s` | コマンドの実行時間              |
| style\*  |          | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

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

## Conda

The `conda` module shows the current [Conda](https://docs.conda.io/en/latest/) environment, if `$CONDA_DEFAULT_ENV` is set.

> [!TIP]
> This does not suppress conda's own prompt modifier, you may want to run `conda config --set changeps1 False`.
> If you use [pixi](https://pixi.sh), you can disable pixi's prompt modifier by running `pixi config set shell.change-ps1 false`.

### オプション

| オプション               | デフォルト                                  | 説明                                                                                                                                                                                                                                                          |
| ------------------- | -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to, if the environment was created via `conda create -p [path]`. `0` means no truncation. Also see the [`directory`](#directory) module. |
| `記号`                | `'🅒 '`                                | 環境名の直前に使用されるシンボルです。                                                                                                                                                                                                                                         |
| `style`             | `'bold green'`                         | モジュールのスタイルです。                                                                                                                                                                                                                                               |
| `format`            | `'via [$symbol$environment]($style) '` | module のフォーマットです。                                                                                                                                                                                                                                           |
| `ignore_base`       | `true`                                 | Ignores `base` environment when activated.                                                                                                                                                                                                  |
| `detect_env_vars`   | `["!PIXI_ENVIRONMENT_NAME"]`           | このモジュールを活性化する環境変数。 If it's a pixi environment, this module is not being triggered by default.                                                                                                                                               |
| `disabled`          | `false`                                | Disables the `conda` module.                                                                                                                                                                                                                |

### 変数

| 変数          | 設定例          | 説明                      |
| ----------- | ------------ | ----------------------- |
| environment | `astronauts` | 現在の conda 環境            |
| symbol      |              | オプション `symbol` の値をミラーする |
| style\*     |              | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[conda]
format = '[$symbol$environment](dimmed green) '
```

## コンテナ

The `container` module displays a symbol and container name, if inside a container.

### オプション

| オプション      | デフォルト                              | 説明                                               |
| ---------- | ---------------------------------- | ------------------------------------------------ |
| `記号`       | `'⬢'`                              | コンテナ内にいる場合、このシンボルが表示されます。                        |
| `style`    | `'bold red dimmed'`                | モジュールのスタイルです。                                    |
| `format`   | `'[$symbol \[$name\]]($style) '` | module のフォーマットです。                                |
| `disabled` | `false`                            | Disables the `container` module. |

### 変数

| 変数      | 設定例                 | 説明                      |
| ------- | ------------------- | ----------------------- |
| name    | `fedora-toolbox:35` | コンテナ名                   |
| symbol  |                     | オプション `symbol` の値をミラーする |
| style\* |                     | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```

## Crystal

The `crystal` module shows the currently installed version of [Crystal](https://crystal-lang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `shard.yml` file
- The current directory contains a `.cr` file

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `記号`                | `'🔮 '`                              | Crystalのバージョンを表示する前に使用される記号です。                                                          |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold red'`                         | モジュールのスタイルです。                                                                           |
| `detect_extensions` | `['cr']`                             | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['shard.yml']`                      | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `disabled`          | `false`                              | Disables the `crystal` module.                                          |

### 変数

| 変数      | 設定例       | 説明                       |
| ------- | --------- | ------------------------ |
| version | `v0.32.1` | The version of `crystal` |
| symbol  |           | オプション `symbol` の値をミラーする  |
| style\* |           | オプション `style` の値をミラーする   |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[crystal]
format = 'via [✨ $version](bold blue) '
```

## Daml

The `daml` module shows the currently used [Daml](https://www.digitalasset.com/developers)
SDK version when you are in the root directory of your Daml project. The `sdk-version` in
the `daml.yaml` file will be used, unless it's overridden by the `DAML_SDK_VERSION`
environment variable.
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `daml.yaml` file

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'Λ '`                               | Damlの記号を表すフォーマット文字列です。                                                                  |
| `style`             | `'bold cyan'`                        | モジュールのスタイルです。                                                                           |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['daml.yaml']`                      | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `disabled`          | `false`                              | Disables the `daml` module.                                             |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v2.2.0` | The version of `daml`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[daml]
format = 'via [D $version](bold bright-green) '
```

## Dart

The `dart` module shows the currently installed version of [Dart](https://dart.dev/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a file with `.dart` extension
- The current directory contains a `.dart_tool` directory
- The current directory contains a `pubspec.yaml`, `pubspec.yml` or `pubspec.lock` file

### オプション

| オプション               | デフォルト                                             | 説明                                                                                      |
| ------------------- | ------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`              | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                       | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🎯 '`                                           | Dartのシンボルを表すフォーマット文字列                                                                   |
| `detect_extensions` | `['dart']`                                        | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['pubspec.yaml', 'pubspec.yml', 'pubspec.lock']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['.dart_tool']`                                  | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold blue'`                                     | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                           | Disables the `dart` module.                                             |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v2.8.4` | The version of `dart`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[dart]
format = 'via [🔰 $version](bold red) '
```

## Deno

The `deno` module shows you your currently installed version of [Deno](https://deno.land/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### オプション

| オプション               | デフォルト                                                                                | 説明                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                                                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🦕 '`                                                                              | Deno のシンボルを表すフォーマット文字列                                                                  |
| `detect_extensions` | `[]`                                                                                 | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                                                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'green bold'`                                                                       | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                                                              | Disables the `deno` module.                                             |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v1.8.3` | The version of `deno`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

### 設定例

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```

## Directory {#directory}

The `directory` module shows the path to your current directory, truncated to
three parent folders. git リポジトリ内にいる場合は、リポジトリのルートで切り捨てられます。

When using the `fish_style_pwd_dir_length` option, instead of hiding the path that is
truncated, you will see a shortened name of each directory based on the number
you enable for the option.

For example, given `~/Dev/Nix/nixpkgs/pkgs` where `nixpkgs` is the repo root,
and the option set to `1`. You will now see `~/D/N/nixpkgs/pkgs`, whereas before
it would have been `nixpkgs/pkgs`.

### オプション

| オプション                    | デフォルト                                                                                                                        | 説明                                                                                                                                       |
| ------------------------ | ---------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length`      | `3`                                                                                                                          | 現在のディレクトリを切り捨てる親フォルダーの数です。                                                                                                               |
| `truncate_to_repo`       | `true`                                                                                                                       | 現在いるgitリポジトリのルートに切り捨てるかどうかです。                                                                                                            |
| `format`                 | `'[$path]($style)[$read_only]($read_only_style) '`                                                                           | module のフォーマットです。                                                                                                                        |
| `style`                  | `'bold cyan'`                                                                                                                | モジュールのスタイルです。                                                                                                                            |
| `disabled`               | `false`                                                                                                                      | Disables the `directory` module.                                                                                         |
| `read_only`              | `'🔒'`                                                                                                                       | このシンボルが表示されている時、現在のディレクトリは読み取り専用です。                                                                                                      |
| `read_only_style`        | `'red'`                                                                                                                      | 読み取り専用シンボルのスタイルです。                                                                                                                       |
| `truncation_symbol`      | `''`                                                                                                                         | 切り捨てられたパスの接頭辞として付けるシンボルです。例: '…/'                                                                                        |
| `before_repo_root_style` |                                                                                                                              | パス名のうち、git リポジトリのルートより上の階層のスタイル。 The default value is equivalent to `style`.                                             |
| `repo_root_style`        |                                                                                                                              | gitリポジトリのルートのスタイルです。 The default value is equivalent to `style`.                                                         |
| `repo_root_format`       | `'[$before_root_path]($before_repo_root_style)[$repo_root]($repo_root_style)[$path]($style)[$read_only]($read_only_style) '` | The format of a git repo when `before_repo_root_style` or `repo_root_style` is defined.                                  |
| `home_symbol`            | `'~'`                                                                                                                        | ホームディレクトリを示すシンボルです。                                                                                                                      |
| `use_os_path_sep`        | `true`                                                                                                                       | Use the OS specific path separator instead of always using `/` (e.g. `\` on Windows) |

<details><summary>このモジュールは、どのようにディレクトリを表示するかについての高度なオプションをいくつか持っています。</summary>

| 詳細設定                        | デフォルト  | 説明                                                                                                                                                                                                     |
| --------------------------- | ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `substitutions`             |        | An Array or table of substitutions to be made to the path.                                                                                                                             |
| `fish_style_pwd_dir_length` | `0`    | fish shellのpwdパスロジックを適用するときに使用する文字数です。                                                                                                                                                                 |
| `use_logical_path`          | `true` | If `true` render the logical path sourced from the shell via `PWD` or `--logical-path`. If `false` instead render the physical filesystem path with symlinks resolved. |

`substitutions` allows you to define arbitrary replacements for literal strings that occur in the path, for example long network
prefixes or development directories of Java. ※これは fish 形式の PWD を無効化します。 It takes an array of the following
key/value pairs:

| Value   | 種類      | 説明                                                      |
| ------- | ------- | ------------------------------------------------------- |
| `from`  | String  | The value to substitute                                 |
| `to`    | String  | The replacement for that value, if found                |
| `regex` | Boolean | (Optional) Whether `from` is a regex |

By using `regex = true`, you can use [Rust's regular expressions](https://docs.rs/regex/latest/regex/#syntax) in `from`.
For instance you can replace every slash except the first with the following:

```toml
substitutions = [
  { from = "^/", to = "<root>/", regex = true },
  { from = "/", to = " | " },
  { from = "^<root>", to = "/", regex = true },
]
```

This will replace `/var/log` to `/ | var | log`.

The old syntax still works, although it doesn't support regular expressions:

```toml
[directory.substitutions]
'/Volumes/network/path' = '/net'
'src/com/long/java/path' = 'mypath'
```

`fish_style_pwd_dir_length` interacts with the standard truncation options in a way that can be surprising at first: if it's non-zero,
the components of the path that would normally be truncated are instead displayed with that many characters. For example, the path
`/built/this/city/on/rock/and/roll`, which would normally be displayed as `rock/and/roll`, would be displayed as
`/b/t/c/o/rock/and/roll` with `fish_style_pwd_dir_length = 1`--the path components that would normally be removed are displayed with
a single character. For `fish_style_pwd_dir_length = 2`, it would be `/bu/th/ci/on/rock/and/roll`.

</details>

### 変数

| 変数      | 設定例                   | 説明                     |
| ------- | --------------------- | ---------------------- |
| path    | `'D:/Projects'`       | カレントディレクトリのパス          |
| style\* | `'black bold dimmed'` | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

<details><summary>gitリポジトリは追加の変数があります。</summary>

Let us consider the path `/path/to/home/git_repo/src/lib`

| 変数                                                         | 設定例                   | 説明                     |
| ---------------------------------------------------------- | --------------------- | ---------------------- |
| before_root_path | `'/path/to/home/'`    | gitルートディレクトリパスの前のパス    |
| repo_root                             | `'git_repo'`          | gitルートディレクトリの名前        |
| path                                                       | `'/src/lib'`          | 残りのパス                  |
| style                                                      | `'black bold dimmed'` | オプション `style` の値をミラーする |
| repo_root_style  | `'underline white'`   | gitルートディレクトリの名前のスタイル   |

</details>

### 設定例

```toml
# ~/.config/starship.toml

[directory]
truncation_length = 8
truncation_symbol = '…/'
```

## Direnv

The `direnv` module shows the status of the current rc file if one is present. The status includes the path to the rc file, whether it is loaded, and whether it has been allowed by `direnv`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                                  | 説明                                                                                 |
| ------------------- | -------------------------------------- | ---------------------------------------------------------------------------------- |
| `format`            | `'[$symbol$loaded/$allowed]($style) '` | module のフォーマットです。                                                                  |
| `記号`                | `'direnv '`                            | Direnv コンテキストの前に表示される記号です。                                                         |
| `style`             | `'bold bright-yellow'`                 | モジュールのスタイルです。                                                                      |
| `disabled`          | `true`                                 | Disables the `direnv` module.                                      |
| `detect_extensions` | `[]`                                   | どの拡張子がこのモジュールをアクティブにするか                                                            |
| `detect_files`      | `['.envrc']`                           | どのファイル名がこのモジュールをアクティブにするか                                                          |
| `detect_folders`    | `[]`                                   | どのフォルダーがこのモジュールをアクティブにするか                                                          |
| `detect_env_vars`   | `['DIRENV_FILE']`                      | Which environment variables should trigger this module.            |
| `allowed_msg`       | `'allowed'`                            | Rcファイルが許可されているとき (allowed) に表示されるメッセージです。                       |
| `not_allowed_msg`   | `'not allowed'`                        | Rcファイルが不許可のとき (not_allowed) に表示されるメッセージです。 |
| `denied_msg`        | `'denied'`                             | Rcファイルが拒否されているとき (denied) に表示されるメッセージです。                        |
| `loaded_msg`        | `'loaded'`                             | Rcファイルがロードされているときに表示されるメッセージです。                                                    |
| `unloaded_msg`      | `'not loaded'`                         | Rcファイルがロードされていないときに表示されるメッセージです。                                                   |

### 変数

| 変数                           | 設定例                 | 説明                                                    |
| ---------------------------- | ------------------- | ----------------------------------------------------- |
| loaded                       | `loaded`            | 現在のrcファイルがロードされているかどうか。                               |
| allowed                      | `denied`            | 現在のrcファイルが許可されているかどうか。                                |
| rc_path | `/home/test/.envrc` | 現在の rc ファイルパス。                                        |
| symbol                       |                     | Mirrors the value of option `symbol`. |
| style\*                      | `red bold`          | Mirrors the value of option `style`.  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[direnv]
disabled = false
```

## Docker Context

The `docker_context` module shows the currently active
[Docker context](https://docs.docker.com/engine/context/working-with-contexts/)
if it's not set to `default` or `desktop-linux`, or if the `DOCKER_MACHINE_NAME`, `DOCKER_HOST` or
`DOCKER_CONTEXT` environment variables are set (as they are meant to override
the context in use).

### オプション

| オプション               | デフォルト                                                                                        | 説明                                                                                                                   |
| ------------------- | -------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$context]($style) '`                                                           | module のフォーマットです。                                                                                                    |
| `記号`                | `'🐳 '`                                                                                      | Dockerコンテキストを表示する前に使用される記号です。                                                                                        |
| `only_with_files`   | `true`                                                                                       | ファイルに一致する場合にのみ表示                                                                                                     |
| `detect_extensions` | `[]`                                                                                         | Which extensions should trigger this module (needs `only_with_files` to be true). |
| `detect_files`      | `['compose.yml', 'compose.yaml', 'docker-compose.yml', 'docker-compose.yaml', 'Dockerfile']` | Which filenames should trigger this module (needs `only_with_files` to be true).  |
| `detect_folders`    | `[]`                                                                                         | Which folders should trigger this module (needs `only_with_files` to be true).    |
| `style`             | `'blue bold'`                                                                                | モジュールのスタイルです。                                                                                                        |
| `disabled`          | `false`                                                                                      | Disables the `docker_context` module.                                                                |

### 変数

| 変数      | 設定例            | 説明                      |
| ------- | -------------- | ----------------------- |
| context | `test_context` | 現在の Docker コンテキスト       |
| symbol  |                | オプション `symbol` の値をミラーする |
| style\* |                | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[docker_context]
format = 'via [🐋 $context](blue bold)'
```

## Dotnet

The `dotnet` module shows the relevant version of the [.NET Core SDK](https://dotnet.microsoft.com/) for the current directory. もし SDKは現在のディレクトリに固定されているのであれば、その固定されたバージョンが表示されます。それ以外の場合、モジュール SDKの最新のインストールバージョンを示します。

デフォルトでは、このモジュールは現在のディレクトリに以下のファイルが
存在する場合にのみプロンプトで表示されます:

- `global.json`
- `project.json`
- `Directory.Build.props`
- `Directory.Build.targets`
- `Packages.props`
- `*.csproj`
- `*.fsproj`
- `*.xproj`

正しく使用するには、.NET Core SDKもインストールする必要があります。

内部的に、このモジュールは自身のバージョン検知のメカニズムを利用します。 Typically it is twice as fast
as running `dotnet --version`, but it may show an incorrect version if your .NET project has an
unusual directory layout. If accuracy is more important than speed, you can disable the mechanism by
setting `heuristic = false` in the module options.

The module will also show the Target Framework Moniker
(<https://docs.microsoft.com/en-us/dotnet/standard/frameworks#supported-target-frameworks>)
when there is a `.csproj` file in the current directory.

### オプション

| オプション               | デフォルト                                                                                                   | 説明                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )(🎯 $tfm )]($style)'`                                                          | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                                                                             | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'.NET '`                                                                                               | dotnetのバージョンを表示する前に使用される記号です。                                                           |
| `heuristic`         | `true`                                                                                                  | より高速なバージョン検出を使用して、starshipの動作を維持します。                                                    |
| `detect_extensions` | `['csproj', 'fsproj', 'xproj']`                                                                         | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['global.json', 'project.json', 'Directory.Build.props', 'Directory.Build.targets', 'Packages.props']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                                                                                    | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold blue'`                                                                                           | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                                                                                 | Disables the `dotnet` module.                                           |

### 変数

| 変数      | 設定例              | 説明                                  |
| ------- | ---------------- | ----------------------------------- |
| version | `v3.1.201`       | The version of `dotnet` sdk         |
| tfm     | `netstandard2.0` | 現在のプロジェクトが対象としているターゲット フレームワーク モニカー |
| symbol  |                  | オプション `symbol` の値をミラーする             |
| style\* |                  | オプション `style` の値をミラーする              |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[dotnet]
symbol = '🥅 '
style = 'green'
heuristic = false
```

## Elixir

The `elixir` module shows the currently installed version of [Elixir](https://elixir-lang.org/) and [Erlang/OTP](https://erlang.org/doc/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `mix.exs` file.

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module elixirのフォーマットです。                                                                 |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'💧 '`                              | Elixir/Erlangのバージョンを表示する前に使用される記号です。                                                    |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['mix.exs']`                        | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold purple'`                      | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `elixir` module.                                           |

### 変数

| 変数                               | 設定例     | 説明                          |
| -------------------------------- | ------- | --------------------------- |
| version                          | `v1.10` | The version of `elixir`     |
| otp_version |         | The otp version of `elixir` |
| symbol                           |         | オプション `symbol` の値をミラーする     |
| style\*                          |         | オプション `style` の値をミラーする      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[elixir]
symbol = '🔮 '
```

## Elm

The `elm` module shows the currently installed version of [Elm](https://elm-lang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `elm.json` file
- The current directory contains a `elm-package.json` file
- The current directory contains a `.elm-version` file
- The current directory contains a `elm-stuff` folder
- The current directory contains `*.elm` files

### オプション

| オプション               | デフォルト                                              | 説明                                                                                      |
| ------------------- | -------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`               | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                        | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🌳 '`                                            | Elmのシンボルを表すフォーマット文字列                                                                    |
| `detect_extensions` | `['elm']`                                          | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['elm.json', 'elm-package.json', '.elm-version']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['elm-stuff']`                                    | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'cyan bold'`                                      | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                            | Disables the `elm` module.                                              |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v0.19.1` | The version of `elm`    |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[elm]
format = 'via [ $version](cyan bold) '
```

## 環境変数

The `env_var` module displays the current value of a selected environment variables.
次の条件のいずれかが満たされると、モジュールが表示されます。

- The `variable` configuration option matches an existing environment variable
- The `variable` configuration option is not defined, but the `default` configuration option is

> [!TIP]
> The order in which env_var modules are shown can be individually set by including
> `${env_var.foo}` in the top level `format` (as it includes a dot, you need to use `${...}`).
> By default, the `env_var` module will simply show all env_var modules in the order they were defined.

> [!TIP]
> Multiple environmental variables can be displayed by using a `.`. (see example)
> If the `variable` configuration option is not set, the module will display value of variable under the name of text after the `.` character.
>
> 例: 次の設定ではUSER環境変数を表示します。
>
> ```toml
> # ~/.config/starship.toml
>
> [env_var.USER]
> default = 'unknown user'
> ```

### オプション

| オプション              | デフォルト                                 | 説明                                                                                                          |
| ------------------ | ------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `記号`               | `""`                                  | 環境変数を表示する前に使用される記号です。                                                                                       |
| `変数`               |                                       | 表示される環境変数です。                                                                                                |
| `デフォルト`            |                                       | 上のvariableが定義されていない場合に表示されるデフォルトの値です。                                                                       |
| `format`           | `"with [$symbol$env_value]($style) "` | module のフォーマットです。                                                                                           |
| `説明`               | `"<env_var module>"`                  | The description of the module that is shown when running `starship explain`.                |
| `disabled`         | `false`                               | Disables the `env_var` module.                                                              |
| `style`            | `"black bold dimmed"`                 | モジュールのスタイルです。                                                                                               |
| `unsafe_no_escape` | `false`                               | When set, the variable value is printed unescaped, so shell prompt codes in it take effect. |

### 変数

| 変数                             | 設定例                                                            | 説明                                         |
| ------------------------------ | -------------------------------------------------------------- | ------------------------------------------ |
| env_value | `Windows NT` (if _variable_ would be `$OS`) | The environment value of option `variable` |
| symbol                         |                                                                | オプション `symbol` の値をミラーする                    |
| style\*                        |                                                                | オプション `style` の値をミラーする                     |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[env_var]
variable = 'SHELL'
default = 'unknown shell'
```

Displaying multiple environmental variables:

```toml
# ~/.config/starship.toml

[env_var.SHELL]
variable = 'SHELL'
default = 'unknown shell'
[env_var.USER]
default = 'unknown user'
```

## Erlang

The `erlang` module shows the currently installed version of [Erlang/OTP](https://erlang.org/doc/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `rebar.config` file.
- The current directory contains a `erlang.mk` file.

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `' '`                               | Erlangのバージョンを表示する前に使用される記号です。                                                           |
| `style`             | `'bold red'`                         | モジュールのスタイルです。                                                                           |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['rebar.config', 'erlang.mk']`      | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `disabled`          | `false`                              | Disables the `erlang` module.                                           |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v22.1.3` | The version of `erlang` |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[erlang]
format = 'via [e $version](bold red) '
```

## Fennel

The `fennel` module shows the currently installed version of [Fennel](https://fennel-lang.org).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a file with the `.fnl` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🧅 '`                              | Fennel のバージョンの前に表示される記号です。                                                              |
| `style`             | `'bold green'`                       | モジュールのスタイルです。                                                                           |
| `detect_extensions` | `['fnl']`                            | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `disabled`          | `true`                               | Disables the `fennel` module.                                           |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v1.2.1` | The version of `fennel` |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[fennel]
symbol = '⫰ '
```

## Fill

The `fill` module fills any extra space on the line with a symbol. If multiple `fill` modules are
present in a line they will split the space evenly between them. これは、他のモジュールの位置合わせに便利です。

### オプション

| オプション      | デフォルト          | 説明                         |
| ---------- | -------------- | -------------------------- |
| `記号`       | `'.'`          | 行を埋めるために使う記号               |
| `style`    | `'bold black'` | モジュールのスタイルです。              |
| `disabled` | `false`        | Disables the `fill` module |

### 設定例

```toml
# ~/.config/starship.toml
format = 'AA $fill BB $fill CC'

[fill]
symbol = '-'
style = 'bold green'
```

このような出力になります:

```
AA -------------------------------------------- BB -------------------------------------------- CC
```

## Fortran

The `fortran` module shows the current compiler version of Fortran.

### オプション

| オプション               | デフォルト                                                                                                                       | 説明                                                                                      |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `記号`                | `'🅵  '`                                                                                                                    | The symbol used before displaying the version of Fortran.               |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                                                                | module のフォーマットです。                                                                       |
| `version_format`    | `'${raw}'`                                                                                                                  | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold purple'`                                                                                                             | モジュールのスタイルです。                                                                           |
| `detect_extensions` | `['f', 'F', 'for', 'FOR', 'ftn', 'FTN', 'f77', 'F77', 'f90', 'F90', 'f95', 'F95','f03', 'F03', 'f08', 'F08', 'f18', 'F18']` | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['fpm.toml']`                                                                                                              | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                                                                                                        | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `commands`          | `[ [ 'gfortran', '--version' ], [ 'flang', '--version' ], [ 'flang-new', '--version' ] ]`                                   | コンパイラを検出する方法                                                                            |
| `disabled`          | `false`                                                                                                                     | Disables the `fortran` module.                                          |

### 変数

| 変数      | 設定例      | 説明                                  |
| ------- | -------- | ----------------------------------- |
| name    | gfortran | コンパイラ名                              |
| version | `14.2.0` | The version of the Fortran compiler |
| symbol  |          | オプション `symbol` の値をミラーする             |
| style\* |          | オプション `style` の値をミラーする              |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['myfortran', '--version']`. StarshipはSTDOUTから結果が得られるまで各コマンドを実行を試みます。

If a Fortran compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/).

## Fossil Branch

The `fossil_branch` module shows the name of the active branch of the check-out in your current directory.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                            | 説明                                                                                     |
| ------------------- | -------------------------------- | -------------------------------------------------------------------------------------- |
| `format`            | `'on [$symbol$branch]($style) '` | module のフォーマットです。 Use `'$branch'` to refer to the current branch name. |
| `記号`                | `' '`                           | 現在のディレクトリのチェックアウトのブランチ名の前に使用されるシンボルです。                                                 |
| `style`             | `'bold purple'`                  | モジュールのスタイルです。                                                                          |
| `truncation_length` | `2^63 - 1`                       | Truncates a Fossil branch name to `N` graphemes                                        |
| `truncation_symbol` | `'…'`                            | ブランチ名が切り捨てられていることを示すための記号です。 You can use `''` for no symbol.           |
| `disabled`          | `true`                           | Disables the `fossil_branch` module.                                   |

### 変数

| 変数      | 設定例     | 説明                      |
| ------- | ------- | ----------------------- |
| branch  | `trunk` | アクティブな Fossil ブランチ      |
| symbol  |         | オプション `symbol` の値をミラーする |
| style\* |         | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[fossil_branch]
symbol = '🦎 '
truncation_length = 4
truncation_symbol = ''
```

## Fossil Metrics

The `fossil_metrics` module will show the number of added and deleted lines in the check-out in your current directory. 少なくとも Fossil バージョン 2.14 (2021-01-20) が必要です。

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション                | デフォルト                                                        | 説明                                                    |
| -------------------- | ------------------------------------------------------------ | ----------------------------------------------------- |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | module のフォーマットです。                                     |
| `added_style`        | `'bold green'`                                               | 追加行数のスタイルです。                                          |
| `deleted_style`      | `'bold red'`                                                 | 削除行数のスタイルです。                                          |
| `only_nonzero_diffs` | `true`                                                       | 変更された項目についてのみステータスを表示します。                             |
| `disabled`           | `true`                                                       | Disables the `fossil_metrics` module. |

### 変数

| 変数                                   | 設定例 | 説明                                          |
| ------------------------------------ | --- | ------------------------------------------- |
| added                                | `1` | 現在の追加行数です。                                  |
| deleted                              | `2` | 現在の削除行数です。                                  |
| added_style\*   |     | Mirrors the value of option `added_style`   |
| deleted_style\* |     | Mirrors the value of option `deleted_style` |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[fossil_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
```

## Google Cloud (`gcloud`)

The `gcloud` module shows the current configuration for [`gcloud`](https://cloud.google.com/sdk/gcloud) CLI.
This is based on the `~/.config/gcloud/active_config` file and the `~/.config/gcloud/configurations/config_{CONFIG NAME}` file and the `CLOUDSDK_CONFIG` env var.
The `CLOUDSDK_CORE_PROJECT` and `CLOUDSDK_COMPUTE_REGION` environment variables, when set, override the `project` and `region` values from the active configuration, mirroring the behavior of `gcloud` itself.

When the module is enabled it will always be active, unless `detect_env_vars` has
been set in which case the module will only be active when one of the
environment variables has been set.

### オプション

| オプション             | デフォルト                                                      | 説明                                            |
| ----------------- | ---------------------------------------------------------- | --------------------------------------------- |
| `format`          | `'on [$symbol$account(@$domain)(\($region\))]($style) '` | module のフォーマットです。                             |
| `記号`              | `'☁️  '`                                                   | 現在のGCPプロファイルを表示する前に表示される記号です。                 |
| `region_aliases`  | `{}`                                                       | GCP名に加えて表示するリージョンのエイリアスです。                    |
| `project_aliases` | `{}`                                                       | GCP名に加えて表示するプロジェクトのエイリアスです。                   |
| `detect_env_vars` | `[]`                                                       | このモジュールを活性化する環境変数です。                          |
| `style`           | `'bold blue'`                                              | モジュールのスタイルです。                                 |
| `disabled`        | `false`                                                    | Disables the `gcloud` module. |

### 変数

| 変数      | 設定例           | 説明                                                                 |
| ------- | ------------- | ------------------------------------------------------------------ |
| region  | `us-central1` | 現在のGCPリージョン                                                        |
| account | `foo`         | 現在のGCPプロファイル                                                       |
| domain  | `example.com` | 現在のGCPプロファイルのドメイン                                                  |
| project |               | 現在のGCPプロジェクト                                                       |
| active  | `デフォルト`       | The active config name written in `~/.config/gcloud/active_config` |
| symbol  |               | オプション `symbol` の値をミラーする                                            |
| style\* |               | オプション `style` の値をミラーする                                             |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### アカウントとプロジェクトを表示

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
```

#### アクティブな設定名のみ表示

```toml
# ~/.config/starship.toml

[gcloud]
format = '[$symbol$active]($style) '
style = 'bold yellow'
```

#### アカウントとエイリアスされたリージョンを表示する

```toml
# ~/.config/starship.toml

[gcloud]
symbol = '️🇬️ '
[gcloud.region_aliases]
us-central1 = 'uc1'
asia-northeast1 = 'an1'
```

#### アカウントとエイリアスされたプロジェクトを表示

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
[gcloud.project_aliases]
very-long-project-name = 'vlpn'
```

## Git Branch

The `git_branch` module shows the active branch of the repo in your current directory.

### オプション

| オプション                | デフォルト                                             | 説明                                                                                                                |
| -------------------- | ------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `always_show_remote` | `false`                                           | ローカルブランチ名と等しい場合でも、リモート追跡ブランチ名を表示します。                                                                              |
| `format`             | `'on [$symbol$branch(:$remote_branch)]($style) '` | module のフォーマットです。 Use `'$branch'` to refer to the current branch name.                            |
| `記号`                 | `' '`                                            | gitブランチのシンボルを表すフォーマット文字列。                                                                                         |
| `style`              | `'bold purple'`                                   | モジュールのスタイルです。                                                                                                     |
| `truncation_length`  | `2^63 - 1`                                        | Truncates a git branch to `N` graphemes.                                                          |
| `truncation_symbol`  | `'…'`                                             | ブランチ名が切り捨てられていることを示すための記号です。 You can use `''` for no symbol.                                      |
| `only_attached`      | `false`                                           | Only show the branch name when not in a detached `HEAD` state.                                    |
| `ignore_branches`    | `[]`                                              | 表示しない名前のリスト。 'master' や 'main' に対して有用です。                                                                          |
| `ignore_remotes`     | `[]`                                              | A list of remotes to avoid displaying. Useful for 'origin' or fetch-only remotes. |
| `ignore_bare_repo`   | `false`                                           | Do not show when in a bare repo.                                                                  |
| `disabled`           | `false`                                           | Disables the `git_branch` module.                                                                 |

### 変数

| 変数                                 | 設定例      | 説明                                                                                                                                                                        |
| ---------------------------------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| branch                             | `master` | The current branch name, falls back to `HEAD` if there's no current branch (e.g. git detached `HEAD`). |
| remote_name   | `origin` | リモート名                                                                                                                                                                     |
| remote_branch | `master` | The name of the branch tracked on `remote_name`.                                                                                                          |
| symbol                             |          | オプション `symbol` の値をミラーする                                                                                                                                                   |
| style\*                            |          | オプション `style` の値をミラーする                                                                                                                                                    |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[git_branch]
symbol = '🌱 '
truncation_length = 4
truncation_symbol = ''
ignore_branches = ['master', 'main']
ignore_remotes = ['origin', 'upstream']
```

## Git コミット

The `git_commit` module shows the current commit hash and also the tag (if any) of the repo in your current directory.

### オプション

| オプション                | デフォルト                          | 説明                                                                |
| -------------------- | ------------------------------ | ----------------------------------------------------------------- |
| `commit_hash_length` | `7`                            | 表示される git コミットハッシュの長さ。                                            |
| `format`             | `'[\($hash$tag\)]($style) '` | module のフォーマットです。                                                 |
| `style`              | `'bold green'`                 | モジュールのスタイルです。                                                     |
| `only_detached`      | `true`                         | Only show git commit hash when in detached `HEAD` state           |
| `tag_disabled`       | `true`                         | Disables showing tag info in `git_commit` module. |
| `tag_max_candidates` | `0`                            | タグ表示で考慮するコミットの数。既定では完全一致のみ許可します。                                  |
| `tag_symbol`         | `' 🏷  '`                      | 表示される情報の前に追加されるタグシンボル                                             |
| `disabled`           | `false`                        | Disables the `git_commit` module.                 |

### 変数

| 変数      | 設定例       | 説明                     |
| ------- | --------- | ---------------------- |
| hash    | `b703eb3` | 現在の git コミットハッシュ       |
| tag     | `v1.0.0`  | タグ情報の表示が有効の場合のタグ名。     |
| style\* |           | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[git_commit]
commit_hash_length = 4
tag_symbol = '🔖 '
```

## Git State

The `git_state` module will show in directories which are part of a git
repository, and where there is an operation in progress, such as: _REBASING_,
_BISECTING_, etc. 進行状況の情報がある場合は (例:REBASING 3/10)、その情報も表示されます。

### オプション

| オプション          | デフォルト                                                           | 説明                                                                                                              |
| -------------- | --------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `rebase`       | `'REBASING'`                                                    | A format string displayed when a `rebase` is in progress.                                       |
| `merge`        | `'MERGING'`                                                     | A format string displayed when a `merge` is in progress.                                        |
| `revert`       | `'REVERTING'`                                                   | A format string displayed when a `revert` is in progress.                                       |
| `cherry_pick`  | `'CHERRY-PICKING'`                                              | A format string displayed when a `cherry-pick` is in progress.                                  |
| `bisect`       | `'BISECTING'`                                                   | A format string displayed when a `bisect` is in progress.                                       |
| `am`           | `'AM'`                                                          | A format string displayed when an `apply-mailbox` (`git am`) is in progress. |
| `am_or_rebase` | `'AM/REBASE'`                                                   | A format string displayed when an ambiguous `apply-mailbox` or `rebase` is in progress.         |
| `style`        | `'bold yellow'`                                                 | モジュールのスタイルです。                                                                                                   |
| `format`       | `'\([$state( $progress_current/$progress_total)]($style)\) '` | module のフォーマットです。                                                                                               |
| `disabled`     | `false`                                                         | Disables the `git_state` module.                                                                |

### 変数

| 変数                                    | 設定例        | 説明                     |
| ------------------------------------- | ---------- | ---------------------- |
| state                                 | `REBASING` | 現在のリポジトリの状態            |
| progress_current | `1`        | 現在の進行状態                |
| progress_total   | `2`        | 全体の進行状態                |
| style\*                               |            | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[git_state]
format = '[\($state( $progress_current of $progress_total)\)]($style) '
cherry_pick = '[🍒 PICKING](bold red)'
```

## Git Metrics

The `git_metrics` module will show the number of added and deleted lines in
the current git repository.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション                | デフォルト                                                        | 説明                                                                                                                                                            |
| -------------------- | ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `added_style`        | `'bold green'`                                               | 追加行数のスタイルです。                                                                                                                                                  |
| `deleted_style`      | `'bold red'`                                                 | 削除行数のスタイルです。                                                                                                                                                  |
| `only_nonzero_diffs` | `true`                                                       | 変更された項目についてのみステータスを表示します。                                                                                                                                     |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | module のフォーマットです。                                                                                                                                             |
| `disabled`           | `true`                                                       | Disables the `git_metrics` module.                                                                                                            |
| `ignore_submodules`  | `false`                                                      | Git サブモジュールの変更を無視します。                                                                                                                                         |
| `mode`               | `"all"`                                                      | Controls how changes are counted: `"unstaged"` counts only unstaged changes; `"all"` counts both staged and unstaged changes. |

### 変数

| 変数                                   | 設定例 | 説明                                          |
| ------------------------------------ | --- | ------------------------------------------- |
| added                                | `1` | 現在の追加行数です。                                  |
| deleted                              | `2` | 現在の削除行数です。                                  |
| added_style\*   |     | Mirrors the value of option `added_style`   |
| deleted_style\* |     | Mirrors the value of option `deleted_style` |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[git_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
mode = "all"
```

## Git Status

The `git_status` module shows symbols representing the state of the repo in your
current directory.

> [!TIP]
> The Git Status module is very slow in Windows directories (for example under `/mnt/c/`) when in a WSL environment.
> You can disable the module or use the `windows_starship` option to use a Windows-native Starship executable to compute `git_status` for those paths.

### オプション

| オプション                  | デフォルト                                           | 説明                                                                                                                                             |
| ---------------------- | ----------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `format`               | `'([\[$all_status$ahead_behind\]]($style) )'` | The default format for `git_status`                                                                                                            |
| `conflicted`           | `'='`                                           | The format shown when this branch has merge conflicts.                                                                         |
| `ahead`                | `'⇡'`                                           | The format shown when this branch is ahead of the branch being tracked.                                                        |
| `behind`               | `'⇣'`                                           | The format shown when this branch is behind the branch being tracked.                                                          |
| `diverged`             | `'⇕'`                                           | The format shown when this branch has diverged from the branch being tracked.                                                  |
| `up_to_date`           | `''`                                            | The format shown when this branch is up to date with the branch being tracked.                                                 |
| `untracked`            | `'?'`                                           | The format shown when there are untracked files in the working directory.                                                      |
| `stashed`              | `'\$'`                                         | The format shown when a stash exists for the local repository.                                                                 |
| `modified`             | `'!'`                                           | The format shown when there are file modifications in the working directory.                                                   |
| `staged`               | `'+'`                                           | The format shown when a new file has been added to the staging area.                                                           |
| `renamed`              | `'»'`                                           | The format shown when a renamed file has been added to the staging area.                                                       |
| `deleted`              | `'✘'`                                           | The format shown when a file's deletion has been added to the staging area.                                                    |
| `typechanged`          | `""`                                            | The format shown when a file's type has been changed in the staging area.                                                      |
| `style`                | `'bold red'`                                    | モジュールのスタイルです。                                                                                                                                  |
| `ignore_submodules`    | `false`                                         | サブモジュールの変更を無視します。                                                                                                                              |
| `worktree_added`       | `""`                                            | The format shown when a new file has been added in the working directory.                                                      |
| `worktree_deleted`     | `""`                                            | The format shown when a file has been deleted in the working directory.                                                        |
| `worktree_modified`    | `""`                                            | The format shown when a file has been modified in the working directory.                                                       |
| `worktree_typechanged` | `""`                                            | The format shown when a file's type has been changed in the working directory.                                                 |
| `index_added`          | `""`                                            | The format shown when a new file has been added to the staging area.                                                           |
| `index_deleted`        | `""`                                            | The format shown when a file has been deleted from the staging area.                                                           |
| `index_modified`       | `""`                                            | The format shown when a file has been modified in the staging area.                                                            |
| `index_typechanged`    | `""`                                            | The format shown when a file's type has been changed in the staging area.                                                      |
| `disabled`             | `false`                                         | Disables the `git_status` module.                                                                                              |
| `windows_starship`     |                                                 | Use this (Linux) path to a Windows Starship executable to render `git_status` when on Windows paths in WSL. |
| `use_git_executable`   | `false`                                         | Do not use `gitoxide` for computing the status, but use the `git` executable instead.                                          |

### 変数

The following variables can be used in `format`:

| 変数                     | 説明                                                                                                                            |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `all_status`           | Shortcut for `$conflicted$stashed$deleted$renamed$modified$typechanged$staged$untracked`.                     |
| `ahead_behind`         | Displays `diverged`, `ahead`, `behind` or `up_to_date` format string based on the current status of the repo. |
| `conflicted`           | Displays `conflicted` when this branch has merge conflicts.                                                   |
| `untracked`            | Displays `untracked` when there are untracked files in the working directory.                                 |
| `stashed`              | Displays `stashed` when a stash exists for the local repository.                                              |
| `modified`             | Displays `modified` when there are file modifications in the working directory.                               |
| `staged`               | Displays `staged` when a new file has been added to the staging area.                                         |
| `renamed`              | Displays `renamed` when a renamed file has been added to the staging area.                                    |
| `deleted`              | Displays `deleted` when a file's deletion has been added to the staging area.                                 |
| `typechanged`          | Displays `typechanged` when a file's type has been changed in the staging area.                               |
| `worktree_added`       | Displays `worktree_added` when a new file has been added in the working directory.                            |
| `worktree_deleted`     | Displays `worktree_deleted` when a file's been deleted in the working directory.                              |
| `worktree_modified`    | Displays `worktree_modified` when a file's been modified in the working directory.                            |
| `worktree_typechanged` | Displays `worktree_typechanged` when a file's type has been changed in the working directory.                 |
| `index_added`          | Displays `index_added` when a new file has been added to the staging area.                                    |
| `index_deleted`        | Displays `index_deleted` when a file has been deleted from the staging area.                                  |
| `index_modified`       | Displays `index_modified` when a file has been modified in the staging area.                                  |
| `index_typechanged`    | Displays `index_typechanged` when a file's type has been changed in the staging area.                         |
| style\*                | オプション `style` の値をミラーする                                                                                                        |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

The following variables can be used in `diverged`:

| 変数             | 説明                        |
| -------------- | ------------------------- |
| `ahead_count`  | 追跡対象のブランチよりこちらが進んでいるコミット数 |
| `behind_count` | 追跡対象のブランチよりこちらが遅れているコミット数 |

The following variables can be used in `conflicted`, `ahead`, `behind`, `untracked`, `stashed`, `modified`, `staged`, `renamed`, `deleted`, `typechanged`, `worktree_added`, `worktree_deleted`, `worktree_modified`, `worktree_typechanged`, `index_added`, `index_deleted`, `index_modified`, and `index_typechanged`:

| 変数      | 説明            |
| ------- | ------------- |
| `count` | ファイルの数を表示します。 |

### 設定例

```toml
# ~/.config/starship.toml

[git_status]
conflicted = '🏳'
ahead = '🏎💨'
behind = '😰'
diverged = '😵'
up_to_date = '✓'
untracked = '🤷'
stashed = '📦'
modified = '📝'
staged = '[++\($count\)](green)'
renamed = '👅'
deleted = '🗑'
```

以下は、追跡対象のブランチと比べて進んでいる・遅れているコミット数を表示します。

```toml
# ~/.config/starship.toml

[git_status]
ahead = '⇡${count}'
diverged = '⇕⇡${ahead_count}⇣${behind_count}'
behind = '⇣${count}'
```

以下は WSL で Windows のパスにある Windows 用の Starship 実行ファイルを使用します。

```toml
# ~/.config/starship.toml

[git_status]
windows_starship = '/mnt/c/Users/username/scoop/apps/starship/current/starship.exe'
```

## Gleam

The `gleam` module shows the currently installed version of [Gleam](https://gleam.run/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `gleam.toml` file
- The current directory contains a file with the `.gleam` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'⭐ '`                               | A format string representing the symbol of Gleam.                       |
| `detect_extensions` | `['gleam']`                          | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['gleam.toml']`                     | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold #FFAFF3'`                     | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `gleam` module.                                            |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v1.0.0` | The version of `gleam`  |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[gleam]
format = 'via [⭐ $version](bold red) '
```

## Go

The `golang` module shows the currently installed version of [Go](https://golang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `go.mod` file
- The current directory contains a `go.sum` file
- The current directory contains a `go.work` file
- The current directory contains a `glide.yaml` file
- The current directory contains a `Gopkg.yml` file
- The current directory contains a `Gopkg.lock` file
- The current directory contains a `.go-version` file
- The current directory contains a `Godeps` directory
- The current directory contains a file with the `.go` extension

### オプション

| オプション               | デフォルト                                                                                     | 説明                                                                                      |
| ------------------- | ----------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                      | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                                                               | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🐹 '`                                                                                   | Go のシンボルを表すフォーマット文字列                                                                    |
| `detect_extensions` | `['go']`                                                                                  | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['go.mod', 'go.sum', 'go.work', 'glide.yaml', 'Gopkg.yml', 'Gopkg.lock', '.go-version']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['Godeps']`                                                                              | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold cyan'`                                                                             | モジュールのスタイルです。                                                                           |
| `not_capable_style` | `'bold red'`                                                                              | go.mod ファイル中の go ディレクティブがインストールされている Go のバージョンと一致しないときのモジュールのスタイル。      |
| `disabled`          | `false`                                                                                   | Disables the `golang` module.                                           |

### 変数

| 変数                               | 設定例       | 説明                                                                                                                                                                          |
| -------------------------------- | --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version                          | `v1.12.1` | The version of `go`                                                                                                                                                         |
| mod_version | `1.16`    | `go` version requirement as set in the go directive of `go.mod`. Will only show if the version requirement does not match the `go` version. |
| symbol                           |           | オプション `symbol` の値をミラーする                                                                                                                                                     |
| style\*                          |           | オプション `style` の値をミラーする                                                                                                                                                      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[golang]
format = 'via [🏎💨 $version](bold cyan) '
```

### Using `mod_version`

```toml
# ~/.config/starship.toml

[golang]
format = 'via [$symbol($version )($mod_version )]($style)'
```

## Guix-shell

The `guix_shell` module shows the [guix-shell](https://guix.gnu.org/manual/devel/en/html_node/Invoking-guix-shell.html) environment.
このモジュールは、 guix-shell 環境内にあるときに表示されます。

### オプション

| オプション      | デフォルト                      | 説明                                                |
| ---------- | -------------------------- | ------------------------------------------------- |
| `format`   | `'via [$symbol]($style) '` | module のフォーマットです。                                 |
| `記号`       | `'🐃 '`                    | Guix-shell のシンボルを表すフォーマット文字列。                     |
| `style`    | `'yellow bold'`            | モジュールのスタイルです。                                     |
| `disabled` | `false`                    | Disables the `guix_shell` module. |

### 変数

| 変数      | 設定例 | 説明                      |
| ------- | --- | ----------------------- |
| symbol  |     | オプション `symbol` の値をミラーする |
| style\* |     | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[guix_shell]
disabled = true
format = 'via [🐂](yellow bold) '
```

## Gradle

The `gradle` module shows the version of the [Gradle Wrapper](https://docs.gradle.org/current/userguide/gradle_wrapper.html)
currently used in the project directory.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `gradle/wrapper/gradle-wrapper.properties` directory.
- The current directory contains a file ending with `.gradle` or `.gradle.kts`.

The `gradle` module is only able to read your Gradle Wrapper version from your config file, we don't execute your wrapper, because of the security concerns.

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🅶 '`                              | Gradle のシンボルを表すフォーマット文字列                                                                |
| `detect_extensions` | `['gradle', 'gradle.kts']`           | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['gradle']`                         | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold bright-cyan'`                 | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `gradle` module.                                           |
| `recursive`         | `false`                              | Enables recursive finding for the `gradle` directory.                   |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v7.5.1` | The version of `gradle` |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

## Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `stack.yaml` file
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### オプション

| オプション               | デフォルト                                | 説明                                             |
| ------------------- | ------------------------------------ | ---------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                              |
| `記号`                | `'λ '`                               | Haskell の記号を表すフォーマット文字列です。                     |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | どの拡張子がこのモジュールをアクティブにするか                        |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | どのファイル名がこのモジュールをアクティブにするか                      |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                      |
| `style`             | `'bold purple'`                      | モジュールのスタイルです。                                  |
| `disabled`          | `false`                              | Disables the `haskell` module. |

### 変数

| 変数                                 | 設定例         | 説明                                                                                      |
| ---------------------------------- | ----------- | --------------------------------------------------------------------------------------- |
| version                            |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot                           | `lts-18.12` | 現在選択されている Stack スナップショットです。                                                             |
| ghc\_version | `9.2.1`     | 現在インストールされている GHC バージョンです。                                                              |
| symbol                             |             | オプション `symbol` の値をミラーする                                                                 |
| style\*                            |             | オプション `style` の値をミラーする                                                                  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

## Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### オプション

| オプション               | デフォルト                                          | 説明                                                                                      |
| ------------------- | ---------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`           | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                    | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `記号`                | `'⌘ '`                                         | A format string representing the symbol of Haxe.                        |
| `style`             | `'bold fg:202'`                                | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                             |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v4.2.5` | The version of `haxe`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```

## Helm

The `helm` module shows the currently installed version of [Helm](https://helm.sh/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `helmfile.yaml` file
- The current directory contains a `Chart.yaml` file

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['helmfile.yaml', 'Chart.yaml']`    | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `記号`                | `'⎈ '`                               | Helm のシンボルを表すフォーマット文字列                                                                  |
| `style`             | `'bold white'`                       | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `helm` module.                                             |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v3.1.1` | The version of `helm`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[helm]
format = 'via [⎈ $version](bold white) '
```

## ホスト名

The `hostname` module shows the system hostname.

### オプション

| オプション             | デフォルト                                  | 説明                                                                                                                                                         |
| ----------------- | -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ssh_only`        | `true`                                 | SSHセッションに接続されている場合にのみホスト名を表示します。                                                                                                                           |
| `ssh_symbol`      | `'🌐 '`                                | SSH セッションに接続しているときのシンボルを表すフォーマット文字列。                                                                                                                       |
| `trim_at`         | `'.'`                                  | この文字が最初にマッチするまでをホスト名と認識します。 `'.'` will stop after the first dot. `''` will disable any truncation.                         |
| `detect_env_vars` | `[]`                                   | このモジュールを活性化する環境変数。                                                                                                                                         |
| `format`          | `'[$ssh_symbol$hostname]($style) in '` | module のフォーマットです。                                                                                                                                          |
| `style`           | `'bold dimmed green'`                  | モジュールのスタイルです。                                                                                                                                              |
| `disabled`        | `false`                                | Disables the `hostname` module.                                                                                                            |
| `aliases`         | `{}`                                   | Translate system hostnames to something else. If `trim_at` is specified, only the first part will be matched and replaced. |

### 変数

| 変数                              | 設定例        | 説明                       |
| ------------------------------- | ---------- | ------------------------ |
| hostname                        | `computer` | コンピュータのホスト名です。           |
| style\*                         |            | オプション `style` の値をミラーする   |
| ssh_symbol | `'🌏 '`    | SSHセッションに接続していることを表すシンボル |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### ホスト名を常に表示する

```toml
# ~/.config/starship.toml

[hostname]
ssh_only = false
format = '[$ssh_symbol](bold blue) on [$hostname](bold red) '
trim_at = '.companyname.com'
disabled = false
```

#### リモートのtmuxセッションでホスト名を非表示にする

```toml
# ~/.config/starship.toml

[hostname]
ssh_only = false
detect_env_vars = ['!TMUX', 'SSH_CONNECTION']
disabled = false
```

#### Replace the hostname with a nickname

```toml
# ~/.config/starship.toml
[hostname]
aliases = { "Max's MacBook Pro" = "home" }
```

## Java

The `java` module shows the currently installed version of [Java](https://www.oracle.com/java/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `pom.xml`, `build.gradle.kts`, `build.sbt`, `.java-version`, `deps.edn`, `project.clj`, `build.boot`, or `.sdkmanrc` file
- The current directory contains a file with the `.java`, `.class`, `.gradle`, `.jar`, `.clj`, or `.cljc` extension

### オプション

| オプション               | デフォルト                                                                                                                 | 説明                                                                                      |
| ------------------- | --------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'`                                                                              | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                                                                                           | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['java', 'class', 'jar', 'gradle', 'clj', 'cljc']`                                                                   | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['pom.xml', 'build.gradle.kts', 'build.sbt', '.java-version', 'deps.edn', 'project.clj', 'build.boot', '.sdkmanrc']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                                                                                                  | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `記号`                | `'☕ '`                                                                                                                | Java の記号を表すフォーマット文字列です。                                                                 |
| `style`             | `'red dimmed'`                                                                                                        | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                                                                                               | Disables the `java` module.                                             |

### 変数

| 変数      | 設定例   | 説明                      |
| ------- | ----- | ----------------------- |
| version | `v14` | The version of `java`   |
| symbol  |       | オプション `symbol` の値をミラーする |
| style\* |       | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[java]
symbol = '🌟 '
```

## JJ Bookmark

The `jj_bookmark` module shows the [Jujutsu](https://docs.jj-vcs.dev/) bookmark when the current directory is in a Jujutsu repository.

It looks at `@ | @-` to find bookmarks and will prioritize displaying those of `@` (after filtering has been applied).

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](#vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](#vcs) (not in `format` by default) with `order = ["jj", "git", "..."]`

### オプション

| オプション               | デフォルト                                                                                     | 説明                                                                                                                   |
| ------------------- | ----------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| `format`            | `"on [$symbol$bookmark(@$remote)$diverged( \\(+$overflow_count others\\))]($style) "` | module のフォーマットです。                                                                                                    |
| `記号`                | `" "`                                                                                    | The symbol used in the `$symbol` variable.                                                           |
| `style`             | `"bold purple"`                                                                           | モジュールのスタイルです。                                                                                                        |
| `truncation_length` | `2^16-1`                                                                                  | Truncates the bookmark's name and remote to `N` graphemes.                                           |
| `truncation_symbol` | `"…"`                                                                                     | ブランチ名が切り捨てられていることを示すための記号です。 You can use `''` for no symbol.                                         |
| `diverged_symbol`   | `"*"`                                                                                     | Symbol used in the `$diverged` variable in the local bookmark diverged from its remote.              |
| `ignore_names`      | `[]`                                                                                      | A list of bookmark names to avoid displaying. Useful for `'master'` or `'main'`.     |
| `ignore_remotes`    | `[]`                                                                                      | A list of bookmark remotes to avoid displaying. Useful for `'upstream'` or `'fork'`. |
| `disabled`          | `false`                                                                                   | Disables the `jj_bookmark` module.                                                                   |

### 変数

| 変数                                    | 設定例      | 説明                                                                       |
| ------------------------------------- | -------- | ------------------------------------------------------------------------ |
| bookmark                              | `main`   | The bookmark's name                                                      |
| remote                                | `origin` | The bookmark's remote, if any                                            |
| diverged\*                            | `*`      | Set when the bookmark is tracked and divergent from its remote           |
| overflow_count\* | `3`      | How many other bookmarks were found (and not ignored) |
| symbol                                |          | オプション `symbol` の値をミラーする                                                  |
| style\*\*                             |          | オプション `style` の値をミラーする                                                   |

- \*: These variables are only set if there is cause: a tracked and divergent bookmark / a non-zero overflow count
- \*\*: この変数はスタイル文字列の一部としてのみ使用できます

### 設定例

```toml
# ~/.config/starship.toml

[jj_bookmark]
ignore_names = ["main", "master"]
diverged_symbol = "⇕"
```

## JJ Change

The `jj_change` module shows the current [Jujutsu](https://docs.jj-vcs.dev/) change and optionally the underlying commit when the current directory is in a Jujutsu repository.

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](#vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](#vcs) (not in `format` by default) with `order = ["jj", "git", "..."]`

### オプション

| オプション                  | デフォルト        | 説明                                                                        |
| ---------------------- | ------------ | ------------------------------------------------------------------------- |
| `format`               | `"$change "` | Format string for the module                                              |
| `prefix_style`         | `bold green` | Value of the `$prefix_style` variable in the format string                |
| `suffix_style`         | `dimmed`     | Value of the `$suffix_style` variable in the format string                |
| `change_offset_style`  | `bold`       | Value of the `$change_offset_style` variable in the format string         |
| `change_hash_length`\* | `7`          | The length of the displayed change hash, when combining prefix and suffix |
| `commit_hash_length`\* | `7`          | The length of the displayed commit hash, when combining prefix and suffix |
| `disabled`             | `false`      | Disable the module                                                        |

\*: The length of `$<id>_prefix` will be `max(<id>_prefix.len(), <id>_hash_length)`, to ensure the shortest unique
prefix is always correctly displayed

### 変数

| 変数                                                              | 設定例    | 説明                                                                                                                                                        |
| --------------------------------------------------------------- | ------ | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| change                                                          |        | The full styled change at once: `[$change_prefix]($prefix_style)[$change_suffix]($suffix_style)([/$change_offset]($change_offset_style))` |
| change_prefix                              | `vpo`  | Current change hash shortest unique prefix                                                                                                                |
| change_suffix                              | `vrqx` | Current change hash, truncated to `change_hash_length` and after removing `change_prefix`                                                                 |
| change_offset                              | `2`    | Offset of the current change, if it is divergent                                                                                                          |
| commit                                                          |        | The full styled commit at once: `[$commit_prefix]($prefix_style)[$commit_suffix]($suffix_style)`                                          |
| commit_prefix                              | `303`  | Current commit hash shortest unique prefix                                                                                                                |
| commit_suffix                              | `63e4` | Current commit hash, truncated to `commit_hash_length` and after removing `commit_prefix`                                                                 |
| prefix_style\*                             |        | Mirrors the value of option `prefix_style`                                                                                                                |
| suffix_style\*                             |        | Mirrors the value of option `suffix_style`                                                                                                                |
| change_offset_style\* |        | Mirrors the value of option `change_offset_style`                                                                                                         |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[jj_change]
format = "($change:$commit) "
```

## JJ Metrics

The `jj_metrics` module shows the number of added and deleted lines in the current [Jujutsu](https://docs.jj-vcs.dev/) repository.

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](#vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](#vcs) (not in `format` by default) with `order = ["jj", "git", "..."]`

### オプション

| オプション                | デフォルト                                                        | 説明                                                |
| -------------------- | ------------------------------------------------------------ | ------------------------------------------------- |
| `added_style`        | `'bold green'`                                               | 追加行数のスタイルです。                                      |
| `deleted_style`      | `'bold red'`                                                 | 削除行数のスタイルです。                                      |
| `only_nonzero_diffs` | `true`                                                       | 変更された項目についてのみステータスを表示します。                         |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | module のフォーマットです。                                 |
| `disabled`           | `false`                                                      | Disables the `jj_metrics` module. |

### 変数

| 変数                                   | 設定例 | 説明                                          |
| ------------------------------------ | --- | ------------------------------------------- |
| added                                | `1` | 現在の追加行数です。                                  |
| deleted                              | `2` | 現在の削除行数です。                                  |
| added_style\*   |     | Mirrors the value of option `added_style`   |
| deleted_style\* |     | Mirrors the value of option `deleted_style` |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[jj_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
```

## JJ Status

The `jj_status` module shows symbols representing the state of the [Jujutsu](https://docs.jj-vcs.dev/) repo in your current directory.

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](#vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](#vcs) (not in `format` by default) with `order = ["jj", "git", "..."]`

### オプション

| オプション                 | デフォルト                       | 説明                                                                                         |
| --------------------- | --------------------------- | ------------------------------------------------------------------------------------------ |
| `format`              | `'([\[$all\]]($style) )'` | The default format for `jj_status`.                                        |
| `conflicted`          | `'!'`                       | The format shown when the current change or a parent has merge conflicts.  |
| `description_empty`   | `'◌'`                       | The format shown when the current change has no description.               |
| `description_present` | `''`                        | The format shown when the current change has a description.                |
| `hidden`              | `''`                        | The format shown when the current change is hidden.                        |
| `immutable`           | `'◆'`                       | The format shown when the current change is immutable.                     |
| `added`               | `'+'`                       | The format shown when a new file has been added in the working directory.  |
| `copied`              | `'='`                       | The format shown when a new file has been copied in the working directory. |
| `deleted`             | `'✘'`                       | The format shown when a file has been deleted in the working directory.    |
| `modified`            | `'~'`                       | The format shown when a file has been modified in the working directory.   |
| `renamed`             | `'»'`                       | The format shown when a file has been renamed in the working directory.    |
| `style`               | `'bold red'`                | モジュールのスタイルです。                                                                              |
| `disabled`            | `false`                     | Disables the `jj_status` module.                                           |

### 変数

The following variables can be used in `format`:

| 変数           | 説明                                                                                                             |
| ------------ | -------------------------------------------------------------------------------------------------------------- |
| `all`        | Shortcut for `$conflicted$description$hidden$immutable$added$copied$deleted$modified$renamed`. |
| `conflicted` | Displays `conflicted` when the current change or a parent has merge conflicts.                 |
| `説明`         | Displays `description_empty` or `description_present` accordingly.                             |
| `hidden`     | Displays `hidden` when the current change is hidden.                                           |
| `immutable`  | Displays `immutable` when the current change is immutable.                                     |
| `added`      | Displays `added` when a file has been added in the working directory.                          |
| `copied`     | Displays `copied` when a file has been copied in the working directory.                        |
| `deleted`    | Displays `deleted` when a file has been deleted in the working directory.                      |
| `modified`   | Displays `modified` when a file has been modified in the working directory.                    |
| `renamed`    | Displays `renamed` when a file has been renamed in the working directory.                      |
| style\*      | Mirrors the value of option `style`.                                                           |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

The following variable can be used in `added`, `copied`, `deleted`, `modified` and `renamed`:

| 変数      | 説明            |
| ------- | ------------- |
| `count` | ファイルの数を表示します。 |

### 設定例

Show symbols:

```toml
# ~/.config/starship.toml

[jj_status]
conflicted = '🏳'
description_present = ""
hidden = '🥷'
immutable = '🔒'
added = '📦'
deleted = '🗑'
modified = '📝'
renamed = '👅'
```

Add `count` to symbols supporting it:

```toml
# ~/.config/starship.toml

[jj_status]
added = "+$count"
copied = "=$count"
deleted = "✘$count"
modified = "~$count"
renamed = "»$count"
```

## ジョブ

The `jobs` module shows the current number of jobs running.
このモジュールは、実行中のバックグラウンドジョブがある場合にのみ表示されます。
The module will show the number of jobs running if there are at least
2 jobs, or more than the `number_threshold` config value, if it exists.
The module will show a symbol if there is at least 1 job, or more than the
`symbol_threshold` config value, if it exists. You can set both values
to 0 in order to _always_ show the symbol and number of jobs, even if there are
0 jobs running.

デフォルトの機能は次のとおりです。

- 0個のジョブ -> 何も表示しません。
- 1 job -> `symbol` is shown.
- 2 jobs or more -> `symbol` + `number` are shown.

> [!WARNING]
> This module is not supported on tcsh.

> [!WARNING]
> The `threshold` option is deprecated, but if you want to use it,
> the module will show the number of jobs running if there is more than 1 job, or
> more than the `threshold` config value, if it exists. If `threshold` is set to 0,
> then the module will also show when there are 0 jobs running.

### オプション

| オプション              | デフォルト                         | 説明                                                                                       |
| ------------------ | ----------------------------- | ---------------------------------------------------------------------------------------- |
| `threshold`\*      | `1`                           | 超過した場合、ジョブの数を表示します。                                                                      |
| `symbol_threshold` | `1`                           | Show `symbol` if the job count is at least `symbol_threshold`.           |
| `number_threshold` | `2`                           | Show the number of jobs if the job count is at least `number_threshold`. |
| `format`           | `'[$symbol$number]($style) '` | module のフォーマットです。                                                                        |
| `記号`               | `'✦'`                         | The string used to represent the `symbol` variable.                      |
| `style`            | `'bold blue'`                 | モジュールのスタイルです。                                                                            |
| `disabled`         | `false`                       | Disables the `jobs` module.                                              |

\*: This option is deprecated, please use the `number_threshold` and `symbol_threshold` options instead.

### 変数

| 変数      | 設定例 | 説明                      |
| ------- | --- | ----------------------- |
| number  | `1` | ジョブの数                   |
| symbol  |     | オプション `symbol` の値をミラーする |
| style\* |     | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[jobs]
symbol = '+ '
number_threshold = 4
symbol_threshold = 0
```

#### Changing process grouping behavior in fish

When using the Fish shell, Starship counts **job groups** instead of individual process IDs by default. This prevents overcounting when a pipeline has multiple processes but only one suspended group. To revert to the legacy PID-based counting, please add the following to your shell config:

```fish
set -g __starship_fish_use_job_groups "false"
```

## Julia

The `julia` module shows the currently installed version of [Julia](https://julialang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `Project.toml` file
- The current directory contains a `Manifest.toml` file
- The current directory contains a file with the `.jl` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['jl']`                             | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['Project.toml', 'Manifest.toml']`  | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `記号`                | `'ஃ '`                               | Juliaのシンボルを表すフォーマット文字列                                                                  |
| `style`             | `'bold purple'`                      | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `julia` module.                                            |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v1.4.0` | The version of `julia`  |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[julia]
symbol = '∴ '
```

## Kotlin

The `kotlin` module shows the currently installed version of [Kotlin](https://kotlinlang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `.kt` or a `.kts` file

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['kt', 'kts']`                      | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `記号`                | `'🅺 '`                              | Kotlinのシンボルを表すフォーマット文字列                                                                 |
| `style`             | `'bold blue'`                        | モジュールのスタイルです。                                                                           |
| `kotlin_binary`     | `'kotlin'`                           | Starshipがバージョンを取得するときに実行するkotlinバイナリを設定します。                                             |
| `disabled`          | `false`                              | Disables the `kotlin` module.                                           |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v1.4.21` | The version of `kotlin` |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[kotlin]
symbol = '🅺 '
```

```toml
# ~/.config/starship.toml

[kotlin]
# Kotlinコンパイラバイナリを使ってバージョンを確認する
kotlin_binary = 'kotlinc'
```

## Kubernetes

Displays the current [Kubernetes context](https://kubernetes.io/docs/concepts/configuration/organize-cluster-access-kubeconfig/#context) name and, if set, the namespace, user and cluster from the kubeconfig file.
The namespace needs to be set in the kubeconfig file, this can be done via
`kubectl config set-context starship-context --namespace astronaut`.
Similarly, the user and cluster can be set with `kubectl config set-context starship-context --user starship-user`
and `kubectl config set-context starship-context --cluster starship-cluster`.
If the `$KUBECONFIG` env var is set the module will use that if not it will use the `~/.kube/config`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.
>
> When the module is enabled it will always be active, unless any of
> `detect_env_vars`, `detect_extensions`, `detect_files` or `detect_folders` have
> been set in which case the module will only be active in directories that match
> those conditions or one of the environmental variables has been set.

### オプション

> [!WARNING]
> The `context_aliases` and `user_aliases` options are deprecated. Use `contexts` and the corresponding `context_alias`
> and `user_alias` options instead.

| オプション               | デフォルト                                                | 説明                                                |
| ------------------- | ---------------------------------------------------- | ------------------------------------------------- |
| `記号`                | `'☸ '`                                               | クラスター名の前に表示されるシンボルを表すフォーマット文字列。                   |
| `format`            | `'[$symbol$context( \($namespace\))]($style) in '` | module のフォーマットです。                                 |
| `style`             | `'cyan bold'`                                        | モジュールのスタイルです。                                     |
| `context_aliases`\* | `{}`                                                 | 表示するコンテキストエイリアスを定義するテーブル。                         |
| `user_aliases`\*    | `{}`                                                 | 表示するユーザーエイリアスを定義するテーブル。                           |
| `detect_extensions` | `[]`                                                 | どの拡張子がこのモジュールをアクティブにするか                           |
| `detect_files`      | `[]`                                                 | どのファイル名がこのモジュールをアクティブにするか                         |
| `detect_folders`    | `[]`                                                 | どのフォルダーがこのモジュールをアクティブにするか                         |
| `detect_env_vars`   | `[]`                                                 | このモジュールを活性化する環境変数です。                              |
| `contexts`          | `[]`                                                 | 特定のコンテキストのカスタマイズされたスタイルとシンボルです。                   |
| `disabled`          | `true`                                               | Disables the `kubernetes` module. |

\*: This option is deprecated, please add `contexts` with the corresponding `context_alias` and `user_alias` options instead.

To customize the style of the module for specific environments, use the following configuration as
part of the `contexts` list:

| 変数                | 説明                                                                                                                       |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `context_pattern` | **Required** Regular expression to match current Kubernetes context name.                                |
| `user_pattern`    | Regular expression to match current Kubernetes user name.                                                |
| `context_alias`   | Context alias to display instead of the full context name.                                               |
| `user_alias`      | User alias to display instead of the full user name.                                                     |
| `style`           | The style for the module when using this context. If not set, will use module's style.   |
| `記号`              | The symbol for the module when using this context. If not set, will use module's symbol. |

Note that all regular expression are anchored with `^<pattern>$` and so must match the whole string. The `*_pattern`
regular expressions may contain capture groups, which can be referenced in the corresponding alias via `$name` and `$N`
(see example below and the
[rust Regex::replace() documentation](https://docs.rs/regex/latest/regex/struct.Regex.html#method.replace)).

### 変数

| 変数        | 設定例                  | 説明                               |
| --------- | -------------------- | -------------------------------- |
| context   | `starship-context`   | 現在の Kubernetes のコンテキスト名          |
| namespace | `starship-namespace` | 設定されている場合、現在の Kubernetes の名前空間名  |
| user      | `starship-user`      | 設定されている場合、現在の Kubernetes のユーザー名  |
| cluster   | `starship-cluster`   | 設定されている場合、現在の Kubernetes のクラスター名 |
| symbol    |                      | オプション `symbol` の値をミラーする          |
| style\*   |                      | オプション `style` の値をミラーする           |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[kubernetes]
format = 'on [⛵ ($user on )($cluster in )$context \($namespace\)](dimmed green) '
disabled = false
contexts = [
  { context_pattern = "dev.local.cluster.k8s", style = "green", symbol = "💔 " },
]
```

Only show the module in directories that contain a `k8s` file.

```toml
# ~/.config/starship.toml

[kubernetes]
disabled = false
detect_files = ['k8s']
```

#### Kubernetes Context specific config

The `contexts` configuration option is used to customise what the current Kubernetes context name looks
like (style and symbol) if the name matches the defined regular expression.

```toml
# ~/.config/starship.toml

[[kubernetes.contexts]]
# "bold red" style + default symbol when Kubernetes current context name equals "production" *and* the current user
# equals "admin_user"
context_pattern = "production"
user_pattern = "admin_user"
style = "bold red"
context_alias = "prod"
user_alias = "admin"

[[kubernetes.contexts]]
# "green" style + a different symbol when Kubernetes current context name contains openshift
context_pattern = ".*openshift.*"
style = "green"
symbol = "💔 "
context_alias = "openshift"

[[kubernetes.contexts]]
# Using capture groups
# Contexts from GKE, AWS and other cloud providers usually carry additional information, like the region/zone.
# The following entry matches on the GKE format (`gke_projectname_zone_cluster-name`)
# and renames every matching kube context into a more readable format (`gke-cluster-name`):
context_pattern = "gke_.*_(?P<cluster>[\\w-]+)"
context_alias = "gke-$cluster"
```

## Line Break

The `line_break` module separates the prompt into two lines.

### オプション

| オプション      | デフォルト   | 説明                                                                                 |
| ---------- | ------- | ---------------------------------------------------------------------------------- |
| `disabled` | `false` | Disables the `line_break` module, making the prompt a single line. |

### 設定例

```toml
# ~/.config/starship.toml

[line_break]
disabled = true
```

## ローカルIP

The `localip` module shows the IPv4 address of the primary network interface.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション      | デフォルト                     | 説明                                             |
| ---------- | ------------------------- | ---------------------------------------------- |
| `ssh_only` | `true`                    | SSHセッションに接続されている場合にのみ、IPアドレスを表示します。            |
| `format`   | `'[$localipv4]($style) '` | module のフォーマットです。                              |
| `style`    | `'bold yellow'`           | モジュールのスタイルです。                                  |
| `disabled` | `true`                    | Disables the `localip` module. |

### 変数

| 変数        | 設定例                                                          | 説明                     |
| --------- | ------------------------------------------------------------ | ---------------------- |
| localipv4 | 192.168.1.13 | プライマリIPv4アドレスが含まれています  |
| style\*   |                                                              | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[localip]
ssh_only = false
format = '@[$localipv4](bold red) '
disabled = false
```

## Lua

The `lua` module shows the currently installed version of [Lua](http://www.lua.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `.lua-version` file
- The current directory contains a `lua` directory
- The current directory contains a file with the `.lua` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🌙 '`                              | Luaのシンボルを表すフォーマット文字列                                                                    |
| `detect_extensions` | `['lua']`                            | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['.lua-version']`                   | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['lua']`                            | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold blue'`                        | モジュールのスタイルです。                                                                           |
| `lua_binary`        | `'lua'`                              | Starshipがバージョンを取得するときに実行するLuaバイナリを設定します。                                                |
| `disabled`          | `false`                              | Disables the `lua` module.                                              |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v5.4.0` | The version of `lua`    |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[lua]
format = 'via [🌕 $version](bold blue) '
```

## Maven

The `maven` module indicates the presence of a Maven project in the current directory. If the [Maven Wrapper](https://maven.apache.org/wrapper/) is enabled, the Maven version will be parsed from `.mvn/wrapper/maven-wrapper.properties` and shown.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `pom.xml` file.
- The current directory contains a `.mvn` directory.

If you use an alternate POM syntax (for example `pom.hocon`), add its filename to `detect_files`.

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🅼 '`                              | A format string representing the symbol of Maven.                       |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['pom.xml']`                        | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['.mvn']`                           | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold bright-cyan'`                 | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `maven` module.                                            |
| `recursive`         | `false`                              | Enables recursive finding for the `.mvn` directory.                     |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v3.2.0` | The version of `maven`  |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

## メモリ使用量

The `memory_usage` module shows current system memory and swap usage.

デフォルトでは、システムスワップの合計がゼロ以外の場合、スワップ使用量が表示されます。

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション       | デフォルト                                     | 説明                                                  |
| ----------- | ----------------------------------------- | --------------------------------------------------- |
| `threshold` | `75`                                      | この閾値を超えない限り、メモリ使用率は表示されません。                         |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | module のフォーマットです。                                   |
| `記号`        | `'🐏 '`                                   | メモリ使用率を表示する前に使用される記号です。                             |
| `style`     | `'bold dimmed white'`                     | モジュールのスタイルです。                                       |
| `disabled`  | `true`                                    | Disables the `memory_usage` module. |

### 変数

| 変数                                | 設定例           | 説明                                                                                 |
| --------------------------------- | ------------- | ---------------------------------------------------------------------------------- |
| ram                               | `31GiB/65GiB` | The usage/total RAM of the current system memory.                  |
| ram_pct      | `48%`         | The percentage of the current system memory.                       |
| swap\*\*                          | `1GiB/4GiB`   | The swap memory size of the current system swap memory file.       |
| swap_pct\*\* | `77%`         | The swap memory percentage of the current system swap memory file. |
| symbol                            | `🐏`          | オプション `symbol` の値をミラーする                                                            |
| style\*                           |               | オプション `style` の値をミラーする                                                             |

\*: This variable can only be used as a part of a style string
\*\*: The SWAP file information is only displayed if detected on the current system

### 設定例

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```

## Meson

The `meson` module shows the current Meson developer environment status.

By default the Meson project name is displayed, if `$MESON_DEVENV` is set.

### オプション

| オプション               | デフォルト                              | 説明                                                                                                                        |
| ------------------- | ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `2^32 - 1`                         | Truncates a project name to `N` graphemes.                                                                |
| `truncation_symbol` | `'…'`                              | The symbol used to indicate a project name was truncated. You can use `''` for no symbol. |
| `format`            | `'via [$symbol$project]($style) '` | module のフォーマットです。                                                                                                         |
| `記号`                | `'⬢ '`                             | The symbol used before displaying the project name.                                                       |
| `style`             | `'blue bold'`                      | モジュールのスタイルです。                                                                                                             |
| `disabled`          | `false`                            | Disables the `meson` module.                                                                              |

### 変数

| 変数      | 設定例        | 説明                             |
| ------- | ---------- | ------------------------------ |
| project | `starship` | The current Meson project name |
| symbol  | `🐏`       | オプション `symbol` の値をミラーする        |
| style\* |            | オプション `style` の値をミラーする         |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[meson]
disabled = false
truncation_symbol = '--'
symbol = ' '
style = 'bold dimmed green'
```

## Mercurial Branch

The `hg_branch` module shows the active branch and topic of the repo in your current directory.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                                     | 説明                                                                                                           |
| ------------------- | ----------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| `記号`                | `' '`                                    | The symbol used before the hg bookmark or branch name of the repo in your current directory. |
| `style`             | `'bold purple'`                           | モジュールのスタイルです。                                                                                                |
| `format`            | `'on [$symbol$branch(:$topic)]($style) '` | module のフォーマットです。                                                                                            |
| `truncation_length` | `2^63 - 1`                                | Truncates the hg branch / topic name to `N` graphemes                                                        |
| `truncation_symbol` | `'…'`                                     | ブランチ名が切り捨てられていることを示すための記号です。                                                                                 |
| `disabled`          | `true`                                    | Disables the `hg_branch` module.                                                             |

### 変数

| 変数      | 設定例       | 説明                          |
| ------- | --------- | --------------------------- |
| branch  | `master`  | The active mercurial branch |
| topic   | `feature` | The active mercurial topic  |
| symbol  |           | オプション `symbol` の値をミラーする     |
| style\* |           | オプション `style` の値をミラーする      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[hg_branch]
format = 'on [🌱 $branch](bold purple)'
truncation_length = 4
truncation_symbol = ''
```

## Mercurial State

The `hg_state` module will show in directories which are part of a mercurial
repository, and where there is an operation in progress, such as: _REBASING_,
_BISECTING_, etc.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション        | デフォルト                       | 説明                                                                            |
| ------------ | --------------------------- | ----------------------------------------------------------------------------- |
| `merge`      | `'MERGING'`                 | A format string displayed when a `merge` is in progress.      |
| `rebase`     | `'REBASING'`                | A format string displayed when a `rebase` is in progress.     |
| `update`     | `'UPDATING'`                | A format string displayed when a `update` is in progress.     |
| `bisect`     | `'BISECTING'`               | A format string displayed when a `bisect` is in progress.     |
| `shelve`     | `'SHELVING'`                | A format string displayed when a `shelve` is in progress.     |
| `graft`      | `'GRAFTING'`                | A format string displayed when a `graft` is in progress.      |
| `transplant` | `'TRANSPLANTING'`           | A format string displayed when a `transplant` is in progress. |
| `histedit`   | `'HISTEDITING'`             | A format string displayed when a `histedit` is in progress.   |
| `style`      | `'bold yellow'`             | モジュールのスタイルです。                                                                 |
| `format`     | `'\([$state]($style)\) '` | module のフォーマットです。                                                             |
| `disabled`   | `true`                      | Disables the `hg_state` module.                               |

### 変数

| 変数                                    | 設定例        | 説明                     |
| ------------------------------------- | ---------- | ---------------------- |
| state                                 | `REBASING` | 現在のリポジトリの状態            |
| progress_current | `1`        | 現在の進行状態                |
| progress_total   | `2`        | 全体の進行状態                |
| style\*                               |            | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

## Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                                                                | 説明                                                               |
| ------------------- | -------------------------------------------------------------------- | ---------------------------------------------------------------- |
| `記号`                | `'mise '`                                                            | The symbol used before displaying _mise_ health. |
| `style`             | `'bold purple'`                                                      | モジュールのスタイルです。                                                    |
| `format`            | `'on [$symbol$health]($style) '`                                     | module のフォーマットです。                                                |
| `detect_extensions` | `[]`                                                                 | どの拡張子がこのモジュールをアクティブにするか                                          |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | どのファイル名がこのモジュールをアクティブにするか                                        |
| `detect_folders`    | `['.mise']`                                                          | どのフォルダーがこのモジュールをアクティブにするか                                        |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.    |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.  |
| `disabled`          | `true`                                                               | Disables the `mise` module.                      |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| health  | `healthy` | The health of _mise_    |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```

## Mojo

The `mojo` module shows the current version of [Mojo programming language](https://www.modular.com/mojo) installed

### オプション

| オプション               | デフォルト                                 | 説明                                                                     |
| ------------------- | ------------------------------------- | ---------------------------------------------------------------------- |
| `format`            | `'with [$symbol($version )]($style)'` | module のフォーマットです。                                                      |
| `記号`                | `'🔥 '`                               | The symbol used before displaying the version of Mojo. |
| `style`             | `'bold 208'`                          | モジュールのスタイルです。                                                          |
| `disabled`          | `false`                               | Disables the `mojo` module.                            |
| `detect_extensions` | `['mojo', '🔥']`                      | どの拡張子がこのモジュールをアクティブにするか                                                |
| `detect_files`      | `[]`                                  | どのファイル名がこのモジュールをアクティブにするか                                              |
| `detect_folders`    | `[]`                                  | どのフォルダーがこのモジュールをアクティブにするか                                              |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `24.4.0` | The version of `mojo`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[mojo]
format = 'via [mojo ($version )($hash )]($style)'
```

## NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### オプション

| オプション      | デフォルト                         | 説明                                                                                              |
| ---------- | ----------------------------- | ----------------------------------------------------------------------------------------------- |
| `記号`       | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | モジュールのスタイルです。                                                                                   |
| `format`   | `'[$symbol($name )]($style)'` | module のフォーマットです。                                                                               |
| `disabled` | `true`                        | Disables the `nats` module.                                                     |

### 変数

| 変数      | 設定例         | 説明                           |
| ------- | ----------- | ---------------------------- |
| name    | `localhost` | The name of the NATS context |
| symbol  |             | オプション `symbol` の値をミラーする      |
| style\* |             | オプション `style` の値をミラーする       |

### 設定例

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```

## Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### オプション

| オプション      | デフォルト                             | 説明                                                                                                   |
| ---------- | --------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | module のフォーマットです。                                                                                    |
| `記号`       | `'🛜 '`                           | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`              | モジュールのスタイルです。                                                                                        |
| `disabled` | `false`                           | Disables the `netns` module.                                                         |

### 変数

| 変数      | 設定例        | 説明                                        |
| ------- | ---------- | ----------------------------------------- |
| name    | `my-netns` | The name of the current network namespace |
| symbol  |            | オプション `symbol` の値をミラーする                   |
| style\* |            | オプション `style` の値をミラーする                    |

### 設定例

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```

## Nim

The `nim` module shows the currently installed version of [Nim](https://nim-lang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `nim.cfg` file
- The current directory contains a file with the `.nim` extension
- The current directory contains a file with the `.nims` extension
- The current directory contains a file with the `.nimble` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module                                                               |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'👑 '`                              | The symbol used before displaying the version of Nim.                   |
| `detect_extensions` | `['nim', 'nims', 'nimble']`          | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['nim.cfg']`                        | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold yellow'`                      | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `nim` module.                                              |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v1.2.0` | The version of `nimc`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[nim]
style = 'yellow'
symbol = '🎣 '
```

## Nix-shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
このモジュールは、nixシェル環境内にあるときに表示されます。

### オプション

| オプション         | デフォルト                                          | 説明                                                                                    |
| ------------- | ---------------------------------------------- | ------------------------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | module のフォーマットです。                                                                     |
| `記号`          | `'❄️  '`                                       | A format string representing the symbol of nix-shell.                 |
| `style`       | `'bold blue'`                                  | モジュールのスタイルです。                                                                         |
| `impure_msg`  | `'impure'`                                     | A format string shown when the shell is impure.                       |
| `pure_msg`    | `'pure'`                                       | A format string shown when the shell is pure.                         |
| `unknown_msg` | `''`                                           | A format string shown when it is unknown if the shell is pure/impure. |
| `disabled`    | `false`                                        | Disables the `nix_shell` module.                                      |
| `heuristic`   | `false`                                        | Attempts to detect new `nix shell`-style shells with a heuristic.     |

### 変数

| 変数      | 設定例     | 説明                                                                                               |
| ------- | ------- | ------------------------------------------------------------------------------------------------ |
| state   | `pure`  | The state of the nix-shell                                                                       |
| name    | `lorri` | The name of the nix-shell                                                                        |
| level   | `1`     | The depth level of the nix-shell (Only when using [Lix](https://lix.systems)) |
| symbol  |         | オプション `symbol` の値をミラーする                                                                          |
| style\* |         | オプション `style` の値をミラーする                                                                           |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```

## Node.js

The `nodejs` module shows the currently installed version of [Node.js](https://nodejs.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `package.json` file
- The current directory contains a `.node-version` file
- The current directory contains a `.nvmrc` file
- The current directory contains a `node_modules` directory
- The current directory contains a file with the `.js`, `.mjs` or `.cjs` extension
- The current directory contains a file with the `.ts`, `.mts` or `.cts` extension

Additionally, the module will be hidden by default if the directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `bunfig.toml`, `bun.lock`, or `bun.lockb` file, overriding the above conditions.

### オプション

| オプション               | デフォルト                                                                                                                               | 説明                                                                                                                                                    |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                                                | module のフォーマットです。                                                                                                                                     |
| `version_format`    | `'v${raw}'`                                                                                                                         | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch`                                                               |
| `記号`                | `' '`                                                                                                                              | A format string representing the symbol of Node.js.                                                                   |
| `detect_extensions` | `['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']`                                                                                          | どの拡張子がこのモジュールをアクティブにするか                                                                                                                               |
| `detect_files`      | `['package.json', '.node-version', '.nvmrc', '!bunfig.toml', '!bun.lock', '!bun.lockb', '!deno.json', '!deno.jsonc', '!deno.lock']` | どのファイル名がこのモジュールをアクティブにするか                                                                                                                             |
| `detect_folders`    | `['node_modules']`                                                                                                                  | どのフォルダーがこのモジュールをアクティブにするか                                                                                                                             |
| `style`             | `'bold green'`                                                                                                                      | モジュールのスタイルです。                                                                                                                                         |
| `disabled`          | `false`                                                                                                                             | Disables the `nodejs` module.                                                                                                         |
| `not_capable_style` | `'bold red'`                                                                                                                        | The style for the module when an engines property in package.json does not match the Node.js version. |

### 変数

| 変数                                   | 設定例        | 説明                                                                                                                                                                                        |
| ------------------------------------ | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version                              | `v13.12.0` | The version of `node`                                                                                                                                                                     |
| engines_version | `>=12.0.0` | `node` version requirement as set in the engines property of `package.json`. Will only show if the version requirement does not match the `node` version. |
| symbol                               |            | オプション `symbol` の値をミラーする                                                                                                                                                                   |
| style\*                              |            | オプション `style` の値をミラーする                                                                                                                                                                    |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[nodejs]
format = 'via [🤖 $version](bold green) '
```

## OCaml

The `ocaml` module shows the currently installed version of [OCaml](https://ocaml.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a file with `.opam` extension or `_opam` directory
- The current directory contains a `esy.lock` directory
- The current directory contains a `dune` or `dune-project` file
- The current directory contains a `jbuild` or `jbuild-ignore` file
- The current directory contains a `.merlin` file
- The current directory contains a file with `.ml`, `.mli`, `.re` or `.rei` extension

### オプション

| オプション                     | デフォルト                                                                      | 説明                                                                                      |
| ------------------------- | -------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`                  | `'via [$symbol($version )(\($switch_indicator$switch_name\) )]($style)'` | モジュールのフォーマット文字列。                                                                        |
| `version_format`          | `'v${raw}'`                                                                | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                      | `'🐫 '`                                                                    | The symbol used before displaying the version of OCaml.                 |
| `global_switch_indicator` | `''`                                                                       | The format string used to represent global OPAM switch.                 |
| `local_switch_indicator`  | `'*'`                                                                      | The format string used to represent local OPAM switch.                  |
| `detect_extensions`       | `['opam', 'ml', 'mli', 're', 'rei']`                                       | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`            | `['dune', 'dune-project', 'jbuild', 'jbuild-ignore', '.merlin']`           | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`          | `['_opam', 'esy.lock']`                                                    | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`                   | `'bold yellow'`                                                            | モジュールのスタイルです。                                                                           |
| `disabled`                | `false`                                                                    | Disables the `ocaml` module.                                            |

### 変数

| 変数                                    | 設定例          | 説明                                                                |
| ------------------------------------- | ------------ | ----------------------------------------------------------------- |
| version                               | `v4.10.0`    | The version of `ocaml`                                            |
| switch_name      | `my-project` | The active OPAM switch                                            |
| switch_indicator |              | Mirrors the value of `indicator` for currently active OPAM switch |
| symbol                                |              | オプション `symbol` の値をミラーする                                           |
| style\*                               |              | オプション `style` の値をミラーする                                            |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[ocaml]
format = 'via [🐪 $version]($style) '
```

## Odin

The `odin` module shows the currently installed version of [Odin](https://odin-lang.org/). By default the module will be shown if the current directory contains a `.odin` file.

### オプション

| オプション               | デフォルト                                | 説明                                                                     |
| ------------------- | ------------------------------------ | ---------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                      |
| `show_commit`       | `false`                              | Shows the commit as part of the version.               |
| `記号`                | `'Ø '`                               | The symbol used before displaying the version of Odin. |
| `style`             | `'bold bright-blue'`                 | モジュールのスタイルです。                                                          |
| `disabled`          | `false`                              | Disables the `odin` module.                            |
| `detect_extensions` | `['odin']`                           | どの拡張子がこのモジュールをアクティブにするか                                                |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                              |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                              |

### 変数

| 変数      | 設定例           | 説明                      |
| ------- | ------------- | ----------------------- |
| version | `dev-2024-03` | The version of `odin`   |
| symbol  |               | オプション `symbol` の値をミラーする |
| style\* |               | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[odin]
format = 'via [󰹩 ($version )]($style)'
show_commit = true
```

## Open Policy Agent

The `opa` module shows the currently installed version of the OPA tool.
By default the module will be shown if the current directory contains a `.rego` file.

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🪖  '`                             | A format string representing the symbol of OPA.                         |
| `detect_extensions` | `['rego']`                           | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold blue'`                        | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `opa` module.                                              |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v0.44.0` | The version of `opa`    |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[opa]
format = 'via [⛑️  $version](bold red) '
```

## OpenStack

The `openstack` module shows the current OpenStack cloud and project. The module
only active when the `OS_CLOUD` env var is set, in which case it will read
`clouds.yaml` file from any of the [default locations](https://docs.openstack.org/python-openstackclient/latest/configuration/index.html#configuration-files).
to fetch the current project in use.

### オプション

| オプション      | デフォルト                                           | 説明                                                                             |
| ---------- | ----------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`   | `'on [$symbol$cloud(\($project\))]($style) '` | module のフォーマットです。                                                              |
| `記号`       | `'☁️  '`                                        | The symbol used before displaying the current OpenStack cloud. |
| `style`    | `'bold yellow'`                                 | モジュールのスタイルです。                                                                  |
| `disabled` | `false`                                         | Disables the `openstack` module.                               |

### 変数

| 変数      | 設定例    | 説明                            |
| ------- | ------ | ----------------------------- |
| cloud   | `corp` | The current OpenStack cloud   |
| project | `dev`  | The current OpenStack project |
| symbol  |        | オプション `symbol` の値をミラーする       |
| style\* |        | オプション `style` の値をミラーする        |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[openstack]
format = 'on [$symbol$cloud(\($project\))]($style) '
style = 'bold yellow'
symbol = '☁️ '
```

## OS

The `os` module shows the current operating system.
OS information is detected via the [os_info](https://lib.rs/crates/os_info) crate.

> [!WARNING]
> The [os_info](https://lib.rs/crates/os_info) crate used by this module is known to be inaccurate on some systems.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション      | デフォルト                 | 説明                                                                     |
| ---------- | --------------------- | ---------------------------------------------------------------------- |
| `format`   | `'[$symbol]($style)'` | module のフォーマットです。                                                      |
| `style`    | `'bold white'`        | モジュールのスタイルです。                                                          |
| `disabled` | `true`                | Disables the `os` module.                              |
| `symbols`  |                       | A table that maps each operating system to its symbol. |

`symbols` allows you to define arbitrary symbols to display for each operating system type.
Operating system types not defined by your configuration use the default symbols table below.
All operating systems currently supported by the module are listed below.
If you would like an operating system to be added, feel free to open a [feature request](https://github.com/starship/starship/issues/new/choose).

```toml
# This is the default symbols table.
[os.symbols]
AIX = "➿ "
Alpaquita = "🔔 "
AlmaLinux = "💠 "
Alpine = "🏔️ "
ALTLinux = "Ⓐ "
Amazon = "🙂 "
Android = "🤖 "
AOSC = "🐱 "
Arch = "🎗️ "
Artix = "🎗️ "
Bazzite = "🎮 "
Bluefin = "🐟 "
CachyOS = "🎗️ "
CentOS = "💠 "
Debian = "🌀 "
DragonFly = "🐉 "
Elementary = "🍏 "
Emscripten = "🔗 "
EndeavourOS = "🚀 "
Fedora = "🎩 "
FreeBSD = "😈 "
Garuda = "🦅 "
Gentoo = "🗜️ "
HardenedBSD = "🛡️ "
Hurd = "🐂 "
Illumos = "🐦 "
Ios = "📱 "
InstantOS = "⏲️ "
Kali = "🐉 "
KDENeon = "⚛️ "
Linux = "🐧 "
Mabox = "📦 "
Macos = "🍎 "
Manjaro = "🥭 "
Mariner = "🌊 "
MidnightBSD = "🌘 "
Mint = "🌿 "
NetBSD = "🚩 "
NixOS = "❄️ "
Nobara = "🎩 "
OpenBSD = "🐡 "
OpenCloudOS = "☁️ "
openEuler = "🦉 "
openSUSE = "🦎 "
OracleLinux = "🦴 "
PikaOS = "🐤 "
Pop = "🍭 "
Raspbian = "🍓 "
Redhat = "🎩 "
RedHatEnterprise = "🎩 "
RockyLinux = "💠 "
Redox = "🧪 "
Solus = "⛵ "
SUSE = "🦎 "
Ubuntu = "🎯 "
Ultramarine = "🔷 "
Unknown = "❓ "
Uos = "🐲 "
Void = " "
Windows = "🪟 "
Zorin = "🔹 "
```

### 変数

| 変数       | 設定例          | 説明                                                                 |
| -------- | ------------ | ------------------------------------------------------------------ |
| symbol   | `🎗️`        | The current operating system symbol from advanced option `symbols` |
| name     | `Arch Linux` | The current operating system name                                  |
| type     | `Arch`       | The current operating system type                                  |
| codename |              | The current operating system codename, if applicable               |
| edition  |              | The current operating system edition, if applicable                |
| version  |              | The current operating system version, if applicable                |
| style\*  |              | オプション `style` の値をミラーする                                             |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[os]
format = "on [($name )]($style)"
style = "bold blue"
disabled = false

[os.symbols]
Windows = " "
Arch = "Arch is the best! "
```

## パッケージのバージョン

The `package` module is shown when the current directory is the repository for a
package, and shows its current version. The module currently supports `npm`, `nimble`, `cargo`,
`poetry`, `python`, `composer`, `gradle`, `julia`, `mix`, `helm`, `shards`, `galaxy`, `daml`, `dart` and `zig` packages.

- [**npm**](https://docs.npmjs.com/cli/commands/npm) – The `npm` package version is extracted from the `package.json` present
  in the current directory
- [**JSR**](https://jsr.io/) – The `jsr` package version is extracted from the `jsr.json`/`jsr.jsonc` or `deno.json`/`deno.jsonc` present in the current directory
- [**Cargo**](https://doc.rust-lang.org/cargo/) – The `cargo` package version is extracted from the `Cargo.toml` present in the current directory
- [**Nimble**](https://github.com/nim-lang/nimble) - The `nimble` package version is extracted from the `*.nimble` file present in the current directory
- [**Poetry**](https://python-poetry.org/) – The `poetry` package version is extracted from the `pyproject.toml` present
  in the current directory
- [**Python**](https://www.python.org) - The `python` package version is extracted from a [PEP 621](https://peps.python.org/pep-0621/) compliant `pyproject.toml` or a `setup.cfg` present in the current directory
- [**Composer**](https://getcomposer.org/) – The `composer` package version is extracted from the `composer.json` present
  in the current directory
- [**Gradle**](https://gradle.org/) – The `gradle` package version is extracted from the `build.gradle` or `build.gradle.kts` present in the current directory
- [**Julia**](https://docs.julialang.org/en/v1/stdlib/Pkg/) - The package version is extracted from the `Project.toml` present in the current directory
- [**Mix**](https://hexdocs.pm/mix/) - The `mix` package version is extracted from the `mix.exs` present in the current directory
- [**Helm**](https://helm.sh/docs/helm/helm_package/) - The `helm` chart version is extracted from the `Chart.yaml` present in the current directory
- [**Maven**](https://maven.apache.org/) - The `maven` package version is extracted from the `pom.xml` present in the current directory
- [**Meson**](https://mesonbuild.com/) - The `meson` package version is extracted from the `meson.build` present in the current directory
- [**Shards**](https://crystal-lang.org/reference/the_shards_command/index.html) - The `shards` package version is extracted from the `shard.yml` present in the current directory
- [**Galaxy**](https://galaxy.ansible.com/) - The `galaxy` package version is extracted from the `galaxy.yml` present in the current directory
- [**V**](https://vlang.io) - The `vlang` package version is extracted from the `v.mod` present in the current directory
- [**SBT**](https://scala-sbt.org) - The `sbt` package version is extracted from the `build.sbt` present in the current directory
- [**Daml**](https://www.digitalasset.com/developers) - The `daml` package version is extracted from the `daml.yaml` present in the current directory
- [**Dart**](https://pub.dev/) - The `dart` package version is extracted from the `pubspec.yaml` present in the current directory
- [**Zig**](https://ziglang.org) - The `zig` package version is extracted from the `build.zig.zon` present in the current directory

> ⚠️ The version being shown is that of the package whose source code is in your
> current directory, not your package manager.

### オプション

| オプション             | デフォルト                             | 説明                                                                                      |
| ----------------- | --------------------------------- | --------------------------------------------------------------------------------------- |
| `format`          | `'is [$symbol$version]($style) '` | module のフォーマットです。                                                                       |
| `記号`              | `'📦 '`                           | パッケージのバージョンを表示する前に使用される記号です。                                                            |
| `version_format`  | `'v${raw}'`                       | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`           | `'bold 208'`                      | モジュールのスタイルです。                                                                           |
| `display_private` | `false`                           | Enable displaying version for packages marked as private.               |
| `disabled`        | `false`                           | Disables the `package` module.                                          |

### 変数

| 変数      | 設定例      | 説明                          |
| ------- | -------- | --------------------------- |
| version | `v1.0.0` | The version of your package |
| symbol  |          | オプション `symbol` の値をミラーする     |
| style\* |          | オプション `style` の値をミラーする      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[package]
format = 'via [🎁 $version](208 bold) '
```

## Perl

The `perl` module shows the currently installed version of [Perl](https://www.perl.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `Makefile.PL` or `Build.PL` file
- The current directory contains a `cpanfile` or `cpanfile.snapshot` file
- The current directory contains a `META.json` file or `META.yml` file
- The current directory contains a `.perl-version` file
- The current directory contains a `.pl`, `.pm` or `.pod`

### オプション

| オプション               | デフォルト                                                                                                    | 説明                                                                                      |
| ------------------- | -------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                     | モジュールのフォーマット文字列。                                                                        |
| `version_format`    | `'v${raw}'`                                                                                              | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🐪 '`                                                                                                  | The symbol used before displaying the version of Perl                                   |
| `detect_extensions` | `['pl', 'pm', 'pod']`                                                                                    | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['Makefile.PL', 'Build.PL', 'cpanfile', 'cpanfile.snapshot', 'META.json', 'META.yml', '.perl-version']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                                                                                     | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold 149'`                                                                                             | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                                                                                  | Disables the `perl` module.                                             |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v5.26.1` | The version of `perl`   |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

### 設定例

```toml
# ~/.config/starship.toml

[perl]
format = 'via [🦪 $version]($style) '
```

## PHP

The `php` module shows the currently installed version of [PHP](https://www.php.net/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `composer.json` file
- The current directory contains a `.php-version` file
- The current directory contains a `.php` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🐘 '`                              | PHPのバージョンを表示する前に使用される記号です。                                                              |
| `detect_extensions` | `['php']`                            | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['composer.json', '.php-version']`  | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'147 bold'`                         | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `php` module.                                              |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v7.3.8` | The version of `php`    |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[php]
format = 'via [🔹 $version](147 bold) '
```

## Pijul Channel

The `pijul_channel` module shows the active channel of the repo in your current directory.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                             | 説明                                                                                                   |
| ------------------- | --------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `記号`                | `' '`                            | The symbol used before the pijul channel name of the repo in your current directory. |
| `style`             | `'bold purple'`                   | モジュールのスタイルです。                                                                                        |
| `format`            | `'on [$symbol$channel]($style) '` | module のフォーマットです。                                                                                    |
| `truncation_length` | `2^63 - 1`                        | Truncates the pijul channel name to `N` graphemes                                                    |
| `truncation_symbol` | `'…'`                             | ブランチ名が切り捨てられていることを示すための記号です。                                                                         |
| `disabled`          | `true`                            | Disables the `pijul` module.                                                         |

## Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated
environment and project name, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP]
> This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### オプション

| オプション                      | デフォルト                                                     | 説明                                                                                                       |
| -------------------------- | --------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | module のフォーマットです。                                                                                        |
| `version_format`           | `'v${raw}'`                                               | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch`. |
| `記号`                       | `'🧚 '`                                                   | 環境名の直前に使用されるシンボルです。                                                                                      |
| `style`                    | `'yellow bold'`                                           | モジュールのスタイルです。                                                                                            |
| `show_default_environment` | `true`                                                    | Whether to indicate that the `default` environment of your project is activated.         |
| `pixi_binary`              | `['pixi']`                                                | Configures the pixi binary that Starship should execute when getting the version.        |
| `detect_extensions`        | `[]`                                                      | どの拡張子がこのモジュールをアクティブにするか                                                                                  |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                              | どのファイル名がこのモジュールをアクティブにするか                                                                                |
| `detect_folders`           | `[]`                                                      | どのフォルダーがこのモジュールをアクティブにするか                                                                                |
| `disabled`                 | `false`                                                   | Disables the `pixi` module.                                                              |

### 変数

| 変数                                | 設定例          | 説明                            |
| --------------------------------- | ------------ | ----------------------------- |
| version                           | `v0.33.0`    | The version of `pixi`         |
| environment                       | `py311`      | The current pixi environment  |
| project_name | `my-project` | The current pixi project name |
| symbol                            |              | オプション `symbol` の値をミラーする       |
| style                             |              | オプション `style` の値をミラーする        |

### 設定例

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```

## Pulumi

The `pulumi` module shows the current username, selected [Pulumi Stack](https://www.pulumi.com/docs/intro/concepts/stack/), and version.

> [!TIP]
> By default the Pulumi version is not shown, since it takes an order of magnitude longer to load then most plugins (~70ms).
> If you still want to enable it, [follow the example shown below](#with-pulumi-version).

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains either `Pulumi.yaml` or `Pulumi.yml`
- A parent directory contains either `Pulumi.yaml` or `Pulumi.yml` unless `search_upwards` is set to `false`

### オプション

| オプション            | デフォルト                                        | 説明                                                                                      |
| ---------------- | -------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`         | `'via [$symbol($username@)$stack]($style) '` | モジュールのフォーマット文字列。                                                                        |
| `version_format` | `'v${raw}'`                                  | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`             | `' '`                                       | A format string shown before the Pulumi stack.                          |
| `style`          | `'bold 5'`                                   | モジュールのスタイルです。                                                                           |
| `search_upwards` | `true`                                       | Enable discovery of pulumi config files in parent directories.          |
| `disabled`       | `false`                                      | Disables the `pulumi` module.                                           |

### 変数

| 変数       | 設定例        | 説明                          |
| -------- | ---------- | --------------------------- |
| version  | `v0.12.24` | The version of `pulumi`     |
| stack    | `dev`      | The current Pulumi stack    |
| username | `alice`    | The current Pulumi username |
| symbol   |            | オプション `symbol` の値をミラーする     |
| style\*  |            | オプション `style` の値をミラーする      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### With Pulumi Version {#with-pulumi-version}

```toml
# ~/.config/starship.toml

[pulumi]
format = '[🛥 ($version )$stack]($style) '
```

#### Without Pulumi version

```toml
# ~/.config/starship.toml
[pulumi]
symbol = '🛥 '
format = '[$symbol$stack]($style) '
```

## PureScript

The `purescript` module shows the currently installed version of [PureScript](https://www.purescript.org/) version.
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `spago.dhall` file
- The current directory contains a `spago.yaml` file
- The current directory contains a `spago.lock` file
- The current directory contains a file with the `.purs` extension

### オプション

| オプション               | デフォルト                                         | 説明                                                                                      |
| ------------------- | --------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`          | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                   | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'<=> '`                                      | The symbol used before displaying the version of PureScript.            |
| `detect_extensions` | `['purs']`                                    | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['spago.dhall', 'spago.yaml', 'spago.lock']` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                          | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold white'`                                | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                       | Disables the `purescript` module.                                       |

### 変数

| 変数      | 設定例      | 説明                          |
| ------- | -------- | --------------------------- |
| version | `0.13.5` | The version of `purescript` |
| symbol  |          | オプション `symbol` の値をミラーする     |
| style\* |          | オプション `style` の値をミラーする      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[purescript]
format = 'via [$symbol$version](bold white)'
```

## Python

The `python` module shows the currently installed version of [Python](https://www.python.org/) and the
current [Python virtual environment](https://docs.python.org/tutorial/venv.html) if one is activated.

If `pyenv_version_name` is set to `true`, it will display the pyenv version
name. Otherwise, it will display the version number from `python --version`.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `.python-version` file
- The current directory contains a `Pipfile` file
- The current directory contains a `__init__.py` file
- The current directory contains a `pyproject.toml` file
- The current directory contains a `requirements.txt` file
- The current directory contains a `setup.py` file
- The current directory contains a `tox.ini` file
- The current directory contains a file with the `.py` extension.
- The current directory contains a file with the `.ipynb` extension.
- The `VIRTUAL_ENV` environment variable is set

### オプション

| オプション                | デフォルト                                                                                                        | 説明                                                                                                    |
| -------------------- | ------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------- |
| `format`             | `'via [${symbol}${pyenv_prefix}(${version} )(\($virtualenv\) )]($style)'`                                  | module のフォーマットです。                                                                                     |
| `version_format`     | `'v${raw}'`                                                                                                  | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch`               |
| `記号`                 | `'🐍 '`                                                                                                      | A format string representing the symbol of Python                                                     |
| `style`              | `'yellow bold'`                                                                                              | モジュールのスタイルです。                                                                                         |
| `pyenv_version_name` | `false`                                                                                                      | pyenvを使用してPythonバージョンを取得します                                                                           |
| `pyenv_prefix`       | `'pyenv '`                                                                                                   | Prefix before pyenv version display, only used if pyenv is used                                       |
| `python_binary`      | `['python', 'python3', 'python2']`                                                                           | Configures the python binaries that Starship should execute when getting the version. |
| `detect_extensions`  | `['py', 'ipynb']`                                                                                            | どの拡張子がこのモジュールをアクティブにするか                                                                               |
| `detect_files`       | `['.python-version', 'Pipfile', '__init__.py', 'pyproject.toml', 'requirements.txt', 'setup.py', 'tox.ini']` | どのファイル名がこのモジュールをアクティブにするか                                                                             |
| `detect_folders`     | `[]`                                                                                                         | どのフォルダーがこのモジュールをアクティブにするか                                                                             |
| `detect_env_vars`    | `['VIRTUAL_ENV']`                                                                                            | Which environment variable(s) should trigger this module                           |
| `generic_venv_names` | `[]`                                                                                                         | Which venv names should be replaced with the parent directory name.                   |
| `disabled`           | `false`                                                                                                      | Disables the `python` module.                                                         |

> [!TIP]
> The `python_binary` variable accepts either:
>
> - a string (e.g. `'python3'`),
> - a list of strings (e.g. `['python', 'python3']`)
> - a list of lists of strings, representing commands with optional arguments (e.g.
>   `[['mise', 'exec', '--', 'python'], ['python3']]`)
>
> Starship will try executing each configured command until it gets a result.
> Note you can only change the binary that Starship executes to get the version
> of Python not the arguments that are used.
>
> The default values and order for `python_binary` was chosen to first identify
> the Python version in a virtualenv/conda environments (which currently still
> add a `python`, no matter if it points to `python3` or `python2`). This has the
> side effect that if you still have a system Python 2 installed, it may be
> picked up before any Python 3 (at least on Linux Distros that always symlink
> `/usr/bin/python` to Python 2). If you do not work with Python 2 anymore but
> cannot remove the system Python 2, changing this to `'python3'` will hide any
> Python version 2, see example below.

### 変数

| 変数                                | 設定例             | 説明                                                                          |
| --------------------------------- | --------------- | --------------------------------------------------------------------------- |
| version                           | `'v3.8.1'`      | The version of `python`                                                     |
| symbol                            | `'🐍 '`         | オプション `symbol` の値をミラーする                                                     |
| style                             | `'yellow bold'` | オプション `style` の値をミラーする                                                      |
| pyenv_prefix | `'pyenv '`      | Mirrors the value of option `pyenv_prefix`                                  |
| virtualenv                        | `'venv'`        | The current `virtualenv` name or the parent if matches `generic_venv_names` |

### 設定例

```toml
# ~/.config/starship.toml

[python]
symbol = '👾 '
pyenv_version_name = true
```

```toml
# ~/.config/starship.toml

[python]
# Only use the `python3` binary to get the version.
python_binary = 'python3'
```

```toml
# ~/.config/starship.toml

[python]
# Use `mise` to get the version.
python_binary = [['mise', 'exec', '--', 'python']]
```

```toml
# ~/.config/starship.toml

[python]
# Potentially dangerous: `uv` can run any binary at `.venv/bin/python` without interaction
python_binary = [['uv', 'run', '--no-python-downloads', '--no-project', 'python']]
```

```toml
# ~/.config/starship.toml

[python]
# Don't trigger for files with the py extension
detect_extensions = []
```

## Quarto

The `quarto` module shows the current installed version of Quarto used in a project.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `_quarto.yml` file
- The current directory contains any `*.qmd` file

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'⨁ '`                               | A format string representing the symbol of Quarto                                       |
| `style`             | `'bold #75AADB'`                     | モジュールのスタイルです。                                                                           |
| `detect_extensions` | `['qmd']`                            | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['_quarto.yml']`                    | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `disabled`          | `false`                              | Disables the `quarto` module.                                           |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `1.4.549` | The version of `quarto` |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

## R

The `rlang` module shows the currently installed version of [R](https://www.r-project.org/). 次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a file with the `.R` extension.
- The current directory contains a file with the `.Rd` extension.
- The current directory contains a file with the `.Rmd` extension.
- The current directory contains a file with the `.Rproj` extension.
- The current directory contains a file with the `.Rsx` extension.
- The current directory contains a `DESCRIPTION` file
- The current directory contains a `.Rproj.user` folder

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'📐'`                               | A format string representing the symbol of R.                           |
| `style`             | `'blue bold'`                        | モジュールのスタイルです。                                                                           |
| `detect_extensions` | `['R', 'Rd', 'Rmd', 'Rproj', 'Rsx']` | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['DESCRIPTION']`                    | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['.Rproj.user']`                    | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `disabled`          | `false`                              | Disables the `r` module.                                                |

### 変数

| 変数      | 設定例           | 説明                      |
| ------- | ------------- | ----------------------- |
| version | `v4.0.5`      | The version of `R`      |
| symbol  |               | オプション `symbol` の値をミラーする |
| style   | `'blue bold'` | オプション `style` の値をミラーする  |

### 設定例

```toml
# ~/.config/starship.toml

[rlang]
format = 'with [📐 $version](blue bold) '
```

## Raku

The `raku` module shows the currently installed version of [Raku](https://www.raku.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `META6.json` file
- The current directory contains a `.p6`, `.pm6`, `.raku`, `.rakumod` or `.pod6`

### オプション

| オプション               | デフォルト                                            | 説明                                                                                      |
| ------------------- | ------------------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version-$vm_version )]($style)'` | モジュールのフォーマット文字列。                                                                        |
| `version_format`    | `'${raw}'`                                       | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🦋 '`                                          | The symbol used before displaying the version of Raku                                   |
| `detect_extensions` | `['p6', 'pm6', 'pod6', 'raku', 'rakumod']`       | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['META6.json']`                                 | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                             | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold 149'`                                     | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                          | Disables the `raku` module.                                             |

### 変数

| 変数                              | 設定例    | 説明                                   |
| ------------------------------- | ------ | ------------------------------------ |
| version                         | `v6.d` | The version of `raku`                |
| vm_version | `moar` | The version of VM `raku` is built on |
| symbol                          |        | オプション `symbol` の値をミラーする              |
| style\*                         |        | オプション `style` の値をミラーする               |

### 設定例

```toml
# ~/.config/starship.toml

[raku]
format = 'via [🦪 $version]($style) '
```

## Red

By default the `red` module shows the currently installed version of [Red](https://www.red-lang.org/).
次の条件のいずれかが満たされると、モジュールが表示されます:

- The current directory contains a file with `.red` or `.reds` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🔺 '`                              | A format string representing the symbol of Red.                         |
| `detect_extensions` | `['red', 'reds']`                    | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'red bold'`                         | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `red` module.                                              |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v2.5.1` | The version of `red`    |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[red]
symbol = '🔴 '
```

## Ruby

By default the `ruby` module shows the currently installed version of [Ruby](https://www.ruby-lang.org/).
次の条件のいずれかが満たされると、モジュールが表示されます:

- The current directory contains a `Gemfile` file
- The current directory contains a `.ruby-version` file
- The current directory contains a `.rb` file
- The environment variables `RUBY_VERSION` or `RBENV_VERSION` are set

Starship gets the current Ruby version by running `ruby -v`.

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'💎 '`                              | Rubyのシンボルを表すフォーマット文字列.                                                  |
| `detect_extensions` | `['rb']`                             | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['Gemfile', '.ruby-version']`       | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `detect_variables`  | `['RUBY_VERSION', 'RBENV_VERSION']`  | Which environment variables should trigger this module.                 |
| `style`             | `'bold red'`                         | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `ruby` module.                                             |

### 変数

| 変数      | 設定例      | 説明                                                          |
| ------- | -------- | ----------------------------------------------------------- |
| version | `v2.5.1` | The version of `ruby`                                       |
| symbol  |          | オプション `symbol` の値をミラーする                                     |
| style\* |          | オプション `style` の値をミラーする                                      |
| gemset  | `test`   | Optional, gets the current RVM gemset name. |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[ruby]
symbol = '🔺 '
```

## Rust

By default the `rust` module shows the currently installed version of [Rust](https://www.rust-lang.org/).
次の条件のいずれかが満たされると、モジュールが表示されます:

- The current directory contains a `Cargo.toml` file
- The current directory contains a file with the `.rs` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🦀 '`                              | Rustのシンボルを表すフォーマット文字列                                                                   |
| `detect_extensions` | `['rs']`                             | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['Cargo.toml']`                     | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold red'`                         | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `rust` module.                                             |

### 変数

| 変数        | 設定例               | 説明                                           |
| --------- | ----------------- | -------------------------------------------- |
| version   | `v1.43.0-nightly` | The version of `rustc`                       |
| numver    | `1.51.0`          | The numeric component of the `rustc` version |
| toolchain | `beta`            | The toolchain version                        |
| symbol    |                   | オプション `symbol` の値をミラーする                      |
| style\*   |                   | オプション `style` の値をミラーする                       |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[rust]
format = 'via [⚙️ $version](red bold)'
```

## Scala

The `scala` module shows the currently installed version of [Scala](https://www.scala-lang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `build.sbt`, `.scalaenv` or `.sbtenv` file
- The current directory contains a file with the `.scala` or `.sbt` extension
- The current directory contains a directory named `.metals`

### オプション

| オプション               | デフォルト                                    | 説明                                                                                      |
| ------------------- | ---------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [${symbol}(${version} )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                              | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['sbt', 'scala']`                       | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['.scalaenv', '.sbtenv', 'build.sbt']`  | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['.metals']`                            | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `記号`                | `'🆂 '`                                  | A format string representing the symbol of Scala.                       |
| `style`             | `'red bold'`                             | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                  | Disables the `scala` module.                                            |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `2.13.5` | The version of `scala`  |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[scala]
symbol = '🌟 '
```

## Scaleway

The `scaleway` module shows the current Scaleway configuration: active profile,
organization, project, [zone](https://www.scaleway.com/en/docs/console/account/reference-content/regions-and-zones/), region and API URL.
It follows the [scaleway SDK](https://github.com/scaleway/scaleway-sdk-go) config file resolution
(`$SCW_CONFIG_PATH` then `$XDG_CONFIG_HOME/scw/config.{yaml,yml}`, then `$HOME/.config/scw/config.{yaml,yml}`),
merging the active profile's settings over the root ones.

The module will display when a Scaleway configuration is set (any of the
following) and credentials are available (`SCW_ACCESS_KEY`/`SCW_SECRET_KEY` or
`access_key`/`secret_key` in the config file), unless `force_display` is set to
`true`:

- `SCW_DEFAULT_ORGANIZATION_ID` environment variable
- `SCW_DEFAULT_PROJECT_ID` environment variable
- `SCW_DEFAULT_REGION` environment variable
- `SCW_DEFAULT_ZONE` environment variable
- `SCW_PROFILE` environment variable
- `SCW_API_URL` environment variable
- or a Scaleway config file containing any of these settings

### オプション

| オプション                  | デフォルト                                             | 説明                                                                          |
| ---------------------- | ------------------------------------------------- | --------------------------------------------------------------------------- |
| `format`               | `"on [$symbol($profile )(\($zone\) )]($style)"` | module のフォーマットです。                                                           |
| `記号`                   | `'☁️  '`                                          | The symbol used before displaying the Scaleway information. |
| `style`                | `'purple'`                                        | モジュールのスタイルです。                                                               |
| `organization_aliases` |                                                   | Table of aliases for organization IDs.                      |
| `project_aliases`      |                                                   | Table of aliases for project IDs.                           |
| `region_aliases`       |                                                   | Table of aliases for regions.                               |
| `zone_aliases`         |                                                   | Table of aliases for zones.                                 |
| `api_url_aliases`      |                                                   | Table of aliases for API URLs.                              |
| `force_display`        | `false`                                           | If `true` displays info even if no credentials are set.     |
| `disabled`             | `true`                                            | Disables the `scaleway` module.                             |

### 変数

| 変数                           | 設定例                        | 説明                                           |
| ---------------------------- | -------------------------- | -------------------------------------------- |
| profile                      | `production`               | The active Scaleway profile                  |
| organization                 | `11111111-1111-1111-...`   | The organization ID, or its alias if defined |
| project                      | `11111111-1111-1111-...`   | The project ID, or its alias if defined      |
| zone                         | `fr-par-1`                 | The default zone, or its alias if defined    |
| region                       | `fr-par`                   | The default region, or its alias if defined  |
| api_url | `https://api.scaleway.com` | The API URL, or its alias if defined         |
| symbol                       |                            | オプション `symbol` の値をミラーする                      |
| style\*                      |                            | オプション `style` の値をミラーする                       |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[scaleway]
format = 'on [$symbol($profile )($project )(\[$zone\] )]($style) '
style = 'violet bold'
symbol = '☁️ '

[scaleway.project_aliases]
'11111111-1111-1111-1111-111111111111' = 'my-project'

[scaleway.region_aliases]
'fr-par' = '🇫🇷'
'nl-ams' = '🇳🇱'

[scaleway.zone_aliases]
'fr-par-1' = '🗼'
'nl-ams-1' = '🌷'
```

## Shell

The `shell` module shows an indicator for currently used shell.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション                  | デフォルト                     | 説明                                                                                                                                     |
| ---------------------- | ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `bash_indicator`       | `'bsh'`                   | A format string used to represent bash.                                                                                |
| `fish_indicator`       | `'fsh'`                   | A format string used to represent fish.                                                                                |
| `zsh_indicator`        | `'zsh'`                   | A format string used to represent zsh.                                                                                 |
| `powershell_indicator` | `'psh'`                   | A format string used to represent powershell.                                                                          |
| `pwsh_indicator`       |                           | A format string used to represent pwsh. The default value mirrors the value of `powershell_indicator`. |
| `ion_indicator`        | `'ion'`                   | A format string used to represent ion.                                                                                 |
| `elvish_indicator`     | `'esh'`                   | A format string used to represent elvish.                                                                              |
| `tcsh_indicator`       | `'tsh'`                   | A format string used to represent tcsh.                                                                                |
| `xonsh_indicator`      | `'xsh'`                   | A format string used to represent xonsh.                                                                               |
| `cmd_indicator`        | `'cmd'`                   | A format string used to represent cmd.                                                                                 |
| `nu_indicator`         | `'nu'`                    | A format string used to represent nu.                                                                                  |
| `unknown_indicator`    | `''`                      | The default value to be displayed when the shell is unknown.                                                           |
| `format`               | `'[$indicator]($style) '` | module のフォーマットです。                                                                                                                      |
| `style`                | `'white bold'`            | モジュールのスタイルです。                                                                                                                          |
| `disabled`             | `true`                    | Disables the `shell` module.                                                                                           |

### 変数

| 変数        | デフォルト | 説明                                                                         |
| --------- | ----- | -------------------------------------------------------------------------- |
| indicator |       | Mirrors the value of `indicator` for currently used shell. |
| style\*   |       | Mirrors the value of option `style`.                       |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[shell]
fish_indicator = '󰈺 '
powershell_indicator = '_'
unknown_indicator = 'mystery shell'
style = 'cyan bold'
disabled = false
```

## SHLVL

The `shlvl` module shows the current [`SHLVL`](https://tldp.org/LDP/abs/html/internalvariables.html#SHLVLREF) ('shell level') environment variable, if it is
set to a number and meets or exceeds the specified threshold.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション           | デフォルト                        | 説明                                                                            |
| --------------- | ---------------------------- | ----------------------------------------------------------------------------- |
| `threshold`     | `2`                          | Display threshold.                                            |
| `format`        | `'[$symbol$shlvl]($style) '` | module のフォーマットです。                                                             |
| `記号`            | `'↕️  '`                     | The symbol used to represent the `SHLVL`.                     |
| `repeat`        | `false`                      | Causes `symbol` to be repeated by the current `SHLVL` amount. |
| `repeat_offset` | `0`                          | Decrements number of times `symbol` is repeated by the offset value           |
| `style`         | `'bold yellow'`              | モジュールのスタイルです。                                                                 |
| `disabled`      | `true`                       | Disables the `shlvl` module.                                  |

### 変数

| 変数      | 設定例 | 説明                           |
| ------- | --- | ---------------------------- |
| shlvl   | `3` | The current value of `SHLVL` |
| symbol  |     | オプション `symbol` の値をミラーする      |
| style\* |     | オプション `style` の値をミラーする       |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[shlvl]
disabled = false
format = '$shlvl level(s) down'
threshold = 3
```

Using `repeat` and `repeat_offset` along with `character` module, one can get
prompt like `❯❯❯` where last character is colored appropriately for return
status code and preceding characters are provided by `shlvl`.

```toml
# ~/.config/starship.toml

[shlvl]
disabled = false
format = '[$symbol]($style)'
repeat = true
symbol = '❯'
repeat_offset = 1
```

## Singularity

The `singularity` module shows the current [Singularity](https://sylabs.io/singularity/) image, if inside a container
and `$SINGULARITY_NAME` is set.

### オプション

| オプション      | デフォルト                            | 説明                                                               |
| ---------- | -------------------------------- | ---------------------------------------------------------------- |
| `format`   | `'[$symbol\[$env\]]($style) '` | module のフォーマットです。                                                |
| `記号`       | `''`                             | A format string displayed before the image name. |
| `style`    | `'bold dimmed blue'`             | モジュールのスタイルです。                                                    |
| `disabled` | `false`                          | Disables the `singularity` module.               |

### 変数

| 変数      | 設定例          | 説明                            |
| ------- | ------------ | ----------------------------- |
| env     | `centos.img` | The current Singularity image |
| symbol  |              | オプション `symbol` の値をミラーする       |
| style\* |              | オプション `style` の値をミラーする        |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```

## Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/)
The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### オプション

| オプション               | デフォルト                               | 説明                                                                                      |
| ------------------- | ----------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'S '`                              | A format string representing the symbol of Solidity                                     |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                      |
| `detect_extensions` | `['sol']`                           | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold blue'`                       | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                             | Disables this module.                                                   |

### 変数

| 変数      | 設定例      | 説明                        |
| ------- | -------- | ------------------------- |
| version | `v0.8.1` | The version of `solidity` |
| symbol  |          | オプション `symbol` の値をミラーする   |
| style\* |          | オプション `style` の値をミラーする    |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```

## Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### オプション

| オプション               | デフォルト                                  | 説明                                                                                                                              |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | 環境パスを切り捨てて表示するディレクトリの数。 `0` means no truncation. Also see the [`directory`](#directory) module. |
| `記号`                | `'🅢 '`                                | 環境名の直前に使用されるシンボルです。                                                                                                             |
| `style`             | `'bold blue'`                          | モジュールのスタイルです。                                                                                                                   |
| `format`            | `'via [$symbol$environment]($style) '` | module のフォーマットです。                                                                                                               |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                    |

### 変数

| 変数          | 設定例          | 説明                      |
| ----------- | ------------ | ----------------------- |
| environment | `astronauts` | 現在の spack 環境            |
| symbol      |              | オプション `symbol` の値をミラーする |
| style\*     |              | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```

## Status

The `status` module displays the exit code of the previous command.
If $success_symbol is empty (default), the module will be shown only if the exit code is not `0`.
終了ステータスは符号付き32ビット整数にキャストされます。

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション                       | デフォルト                                                                            | 説明                                                                                                   |
| --------------------------- | -------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `format`                    | `'[$symbol$status]($style) '`                                                    | モジュールのフォーマットです。                                                                                      |
| `記号`                        | `'❌'`                                                                            | プログラムエラー時に表示される記号です。                                                                                 |
| `success_symbol`            | `''`                                                                             | プログラム成功時に表示される記号です。                                                                                  |
| `not_executable_symbol`     | `'🚫'`                                                                           | ファイルが実行可能ファイルでないときに表示されるシンボルです。                                                                      |
| `not_found_symbol`          | `'🔍'`                                                                           | コマンドが見つからないときに表示されるシンボルです。                                                                           |
| `sigint_symbol`             | `'🧱'`                                                                           | SIGINT (Ctrl + c) に際して表示されるシンボルです。                                                |
| `signal_symbol`             | `'⚡'`                                                                            | 任意のシグナルに対して表示されるシンボルです。                                                                              |
| `style`                     | `'bold red'`                                                                     | モジュールのスタイルです。                                                                                        |
| `success_style`             |                                                                                  | The style used on program success (defaults to `style` if unset). |
| `failure_style`             |                                                                                  | The style used on program failure (defaults to `style` if unset). |
| `recognize_signal_code`     | `true`                                                                           | 終了ステータスからシグナルへのマッピングを有効にします。                                                                         |
| `map_symbol`                | `false`                                                                          | 終了ステータスからシンボルへのマッピングを有効にします。                                                                         |
| `pipestatus`                | `false`                                                                          | パイプステータス表示を有効にします。                                                                                   |
| `pipestatus_separator`      | <code>&vert;</code>                                          | パイプラインの各要素を分割するのに使う記号を指定します。フォーマット文字列がサポートされます。                                                      |
| `pipestatus_format`         | `'\[$pipestatus\] => [$symbol$common_meaning$signal_name$maybe_int]($style) '` | コマンドがパイプラインである場合のモジュールのフォーマットです。                                                                     |
| `pipestatus_segment_format` |                                                                                  | When specified, replaces `format` when formatting pipestatus segments                                |
| `disabled`                  | `true`                                                                           | Disables the `status` module.                                                        |

### 変数

| 変数                                  | 設定例     | 説明                                                                                           |
| ----------------------------------- | ------- | -------------------------------------------------------------------------------------------- |
| status                              | `127`   | 直前のコマンドの終了ステータス                                                                              |
| hex_status     | `0x7F`  | 直前のコマンドの終了ステータスを16進数で表記したもの                                                                  |
| int                                 | `127`   | 直前のコマンドの終了ステータス                                                                              |
| common_meaning | `ERROR` | シグナルでない場合、終了ステータスの意味                                                                         |
| signal_number  | `9`     | シグナルで終了した場合、終了ステータスに対応するシグナル番号                                                               |
| signal_name    | `KILL`  | シグナルで終了した場合、終了ステータスに対応するシグナル名                                                                |
| maybe_int      | `7`     | 対応する意味が見つからない場合にのみ、終了コード番号を含みます。                                                             |
| pipestatus                          |         | パイプラインプログラムの終了ステータスの表示です。pipestatus_format の中でのみ使用できます。                 |
| symbol                              |         | オプション `symbol` の値をミラーする                                                                      |
| style\*                             |         | Mirrors the value of option `success_style` on program success and `failure_style` otherwise |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[status]
style = 'bg:blue'
symbol = '🔴 '
success_symbol = '🟢 SUCCESS'
format = '[\[$symbol$common_meaning$signal_name$maybe_int\]]($style) '
map_symbol = true
disabled = false
```

## Sudo

The `sudo` module displays if sudo credentials are currently cached.
モジュールは資格情報がキャッシュされている場合にのみ表示されます。

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション              | デフォルト                    | 説明                                                                                          |
| ------------------ | ------------------------ | ------------------------------------------------------------------------------------------- |
| `format`           | `'[as $symbol]($style)'` | モジュールのフォーマットです。                                                                             |
| `記号`               | `'🧙 '`                  | 資格情報がキャッシュされたときに表示されるシンボルです。                                                                |
| `style`            | `'bold blue'`            | モジュールのスタイルです。                                                                               |
| `allow_windows`    | `false`                  | Windows にはデフォルトで sudo がないため、既定で無効になります。                                                     |
| `disabled`         | `true`                   | Disables the `sudo` module.                                                 |
| `use_legacy_check` | `false`                  | Uses the legacy sudo check for compatibility with older versions of `sudo`. |

### 変数

| 変数      | 設定例 | 説明                      |
| ------- | --- | ----------------------- |
| symbol  |     | オプション `symbol` の値をミラーする |
| style\* |     | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[sudo]
style = 'bold green'
symbol = '👩‍💻 '
disabled = false
```

```toml
# Windows では
# $HOME\.starship\config.toml

[sudo]
allow_windows = true
disabled = false
```

## Swift

By default the `swift` module shows the currently installed version of [Swift](https://swift.org/).
次の条件のいずれかが満たされると、モジュールが表示されます:

- The current directory contains a `Package.swift` file
- The current directory contains a file with the `.swift` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🐦 '`                              | Swift のシンボルを表すフォーマット文字列                                                                 |
| `detect_extensions` | `['swift']`                          | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['Package.swift']`                  | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold 202'`                         | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `swift` module.                                            |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v5.2.4` | The version of `swift`  |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[swift]
format = 'via [🏎  $version](red bold)'
```

## Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both Hashicorp Terraform and OpenTofu for version detection.

> [!TIP]
> By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `.terraform` folder
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### オプション

| オプション               | デフォルト                                                   | 説明                                                                                      |
| ------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$workspace]($style) '`                    | モジュールのフォーマット文字列。                                                                        |
| `version_format`    | `'v${raw}'`                                             | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'💠 '`                                                 | ワークスペースの前に表示されるフォーマット文字列。                                                               |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                                    | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `['.terraform']`                                        | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold 105'`                                            | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                                 | Disables the `terraform` module.                                        |
| `commands`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.                            |

### 変数

| 変数        | 設定例        | 説明                         |
| --------- | ---------- | -------------------------- |
| version   | `v0.12.24` | The version of `terraform` |
| workspace | `デフォルト`    | 現在のTerraformワークスペース        |
| symbol    |            | オプション `symbol` の値をミラーする    |
| style\*   |            | オプション `style` の値をミラーする     |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### With Terraform Version {#with-terraform-version}

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$version $workspace]($style) '
```

#### Terraform バージョン表示なし

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$workspace]($style) '
```

## 時刻

The `time` module shows the current **local** time.
The `format` configuration value is used by the [`jiff`](https://crates.io/crates/jiff) crate to control how the time is displayed. Take a look [at the jiff strftime docs](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) to see what options are available.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション             | デフォルト                   | 説明                                                                                                                                                                                 |
| ----------------- | ----------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `format`          | `'at [$time]($style) '` | モジュールのフォーマット文字列。                                                                                                                                                                   |
| `use_12hr`        | `false`                 | 12時間のフォーマットを有効にします。                                                                                                                                                                |
| `time_format`     | この表の下を参照してください          | The [jiff format string](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) used to format the time.                                                         |
| `style`           | `'bold yellow'`         | モジュールのスタイルです。                                                                                                                                                                      |
| `utc_time_offset` | `'local'`               | 使用するUTCオフセットを設定します。 Either an IANA time zone name or a range from -24 &lt; x &lt; 24. フロートが30/45分のタイムゾーンオフセットに対応できるようにします。 |
| `disabled`        | `true`                  | Disables the `time` module.                                                                                                                                        |
| `time_range`      | `'-'`                   | モジュールを表示する時間帯を設定します。時刻は24時間形式で指定する必要があります。                                                                                                                                         |

If `use_12hr` is `true`, then `time_format` defaults to `'%r'`. Otherwise, it defaults to `'%T'`.
Manually setting `time_format` will override the `use_12hr` setting.

### 変数

| 変数      | 設定例        | 説明                     |
| ------- | ---------- | ---------------------- |
| time    | `13:08:10` | 現在時刻                   |
| style\* |            | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### With UTC offset

```toml
# ~/.config/starship.toml

[time]
disabled = false
format = '🕙[\[ $time \]]($style) '
time_format = '%T'
utc_time_offset = '-5'
time_range = '10:00:00-14:00:00'
```

#### With Timezone name

```toml
# ~/.config/starship.toml

[time]
disabled = false
time_format = '%T'
utc_time_offset = 'Europe/Berlin'
```

## Typst

The `typst` module shows the current installed version of Typst used in a project.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `template.typ` file
- The current directory contains any `*.typ` file

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'t '`                               | A format string representing the symbol of Typst                                        |
| `style`             | `'bold #0093A7'`                     | モジュールのスタイルです。                                                                           |
| `detect_extensions` | `['typ']`                            | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['template.typ']`                   | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `disabled`          | `false`                              | Disables the `typst` module.                                            |

### 変数

| 変数                                 | 設定例      | 説明                                                                   |
| ---------------------------------- | -------- | -------------------------------------------------------------------- |
| version                            | `v0.9.0` | The version of `typst`, alias for typst_version |
| typst_version | `デフォルト`  | 現在の Typst バージョン                                                      |
| symbol                             |          | オプション `symbol` の値をミラーする                                              |
| style\*                            |          | オプション `style` の値をミラーする                                               |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

## ユーザー名

The `username` module shows active user's username.
次の条件のいずれかが満たされると、モジュールが表示されます:

- 現在のユーザーが root/admin である
- カレントユーザーが、ログインしているユーザーとは異なる
- ユーザーがSSHセッションとして接続されている
- The variable `show_always` is set to true
- The array `detect_env_vars` contains at least the name of one environment variable, that is set

> [!TIP]
> SSH connection is detected by checking environment variables
> `SSH_CONNECTION`, `SSH_CLIENT`, and `SSH_TTY`. お使いの SSH ホストがこれらの変数を設定しない場合、回避策として例えばこれらの変数にダミー値を設定してください。

### オプション

| オプション             | デフォルト                   | 説明                                                            |
| ----------------- | ----------------------- | ------------------------------------------------------------- |
| `style_root`      | `'bold red'`            | ユーザーが root/admin のときに使用されるスタイルです。                             |
| `style_user`      | `'bold yellow'`         | 非rootユーザーに使用されるスタイルです。                                        |
| `detect_env_vars` | `[]`                    | このモジュールを活性化する環境変数。                                            |
| `format`          | `'[$user]($style) in '` | module のフォーマットです。                                             |
| `show_always`     | `false`                 | Always shows the `username` module.           |
| `disabled`        | `false`                 | Disables the `username` module.               |
| `aliases`         | `{}`                    | Translate system usernames to something else. |

### 変数

| 変数      | 設定例          | 説明                                                                                                          |
| ------- | ------------ | ----------------------------------------------------------------------------------------------------------- |
| `style` | `'red bold'` | Mirrors the value of option `style_root` when root is logged in and `style_user` otherwise. |
| `user`  | `'matchai'`  | 現在ログインしているユーザーID。                                                                                           |

### 設定例

#### Always show the username

```toml
# ~/.config/starship.toml

[username]
style_user = 'white bold'
style_root = 'black bold'
format = 'user: [$user]($style) '
disabled = false
show_always = true
aliases = { "corpuser034g" = "matchai" }
```

## Vagrant

The `vagrant` module shows the currently installed version of [Vagrant](https://www.vagrantup.com/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `Vagrantfile` file

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'⍱ '`                               | Vagrant のシンボルを表すフォーマット文字列.                                              |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['Vagrantfile']`                    | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'cyan bold'`                        | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `vagrant` module.                                          |

### 変数

| 変数      | 設定例              | 説明                       |
| ------- | ---------------- | ------------------------ |
| version | `Vagrant 2.2.10` | The version of `Vagrant` |
| symbol  |                  | オプション `symbol` の値をミラーする  |
| style\* |                  | オプション `style` の値をミラーする   |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[vagrant]
format = 'via [⍱ $version](bold white) '
```

## V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### オプション

| オプション               | デフォルト                                        | 説明                                                                                      |
| ------------------- | -------------------------------------------- | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`         | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                                  | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'V '`                                       | V のシンボルを表すフォーマット文字列                                                                     |
| `detect_extensions` | `['v']`                                      | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                         | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'blue bold'`                                | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                                      | Disables the `vlang` module.                                            |

### 変数

| 変数      | 設定例    | 説明                      |
| ------- | ------ | ----------------------- |
| version | `v0.2` | The version of `v`      |
| symbol  |        | オプション `symbol` の値をミラーする |
| style\* |        | オプション `style` の値をミラーする  |

### 設定例

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```

## VCS

> Note the module is enabled by default but **not** included in the default list because that would be a breaking change.
> Additionally, the exact format of the module may change in the future, for example to handle right-aligned prompt.

The `vcs` module displays the current active Version Control System (VCS).
The module will be shown only if a configured VCS is currently in use.

### オプション

| オプション            | デフォルト                                                       | 説明                                                                    |
| ---------------- | ----------------------------------------------------------- | --------------------------------------------------------------------- |
| `order`          | `["git", "jj", "hg", "pijul", "fossil"]`                    | The order in which to search VCSes.                   |
| `fossil_modules` | `"$fossil_branch$fossil_metrics"`                           | Modules to show when a Fossil repository is found.    |
| `git_modules`    | `"$git_branch$git_commit$git_state$git_metrics$git_status"` | Modules to show when a Git repository is found.       |
| `hg_modules`     | `"$hg_branch$hg_state"`                                     | Modules to show when a Mercurial repository is found. |
| `jj_modules`     | `"$jj_bookmark$jj_change$jj_metrics$jj_status"`             | Modules to show when a Jujutsu repository is found.   |
| `pijul_modules`  | `"$pijul_channel"`                                          | Modules to show when a Pijul repository is found.     |
| `disabled`       | `false`                                                     | Disables the `vcs` module.                            |

### 設定例

```toml
# ~/.config/starship.toml

[vcs]
# Will look for Git then Pijul if not found but not for other VCSes at all
order = [
  "git",
  "pijul",
]
# Any module (except `$vcs` itself to avoid infinite loops) can be included here
git_modules = "$git_branch${custom.foo}"

# See documentation for custom modules
[custom.foo]
command = 'echo foo'
detect_files = ['foo']
when = ''' test "$HOME" = "$PWD" '''
format = ' transcending [$output]($style)'
```

## VCSH

The `vcsh` module displays the current active [VCSH](https://github.com/RichiH/vcsh) repository.
モジュールは、現在使用中のリポジトリがある場合にのみ表示されます。

### オプション

| オプション      | デフォルト                            | 説明                                          |
| ---------- | -------------------------------- | ------------------------------------------- |
| `記号`       | `''`                             | リポジトリ名の前に表示される記号です。                         |
| `style`    | `'bold yellow'`                  | モジュールのスタイルです。                               |
| `format`   | `'vcsh [$symbol$repo]($style) '` | module のフォーマットです。                           |
| `disabled` | `false`                          | Disables the `vcsh` module. |

### 変数

| 変数      | 設定例                                         | 説明                      |
| ------- | ------------------------------------------- | ----------------------- |
| repo    | `dotfiles` if in a VCSH repo named dotfiles | アクティブなリポジトリ名            |
| symbol  |                                             | オプション `symbol` の値をミラーする |
| style\* | `black bold dimmed`                         | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[vcsh]
format = '[🆅 $repo](bold blue) '
```

## XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). デフォルトでは次のいずれかの条件が満たされると、モジュールがアクティブになります。

- The current directory contains a `xmake.lua` file

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'△ '`                               | The symbol used before the version of xmake.                            |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `['xmake.lua']`                      | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |
| `style`             | `'bold green'`                       | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `xmake` module.                                            |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v2.9.5` | The version of xmake    |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

## Zig

By default the `zig` module shows the currently installed version of [Zig](https://ziglang.org/).
次の条件のいずれかが満たされると、モジュールが表示されます:

- The current directory contains a `.zig` file

### オプション

| オプション               | デフォルト                                | 説明                                                                                      |
| ------------------- | ------------------------------------ | --------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                                       |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'↯ '`                               | Zig のバージョンの前に表示されるシンボルです。                                                               |
| `style`             | `'bold yellow'`                      | モジュールのスタイルです。                                                                           |
| `disabled`          | `false`                              | Disables the `zig` module.                                              |
| `detect_extensions` | `['zig']`                            | どの拡張子がこのモジュールをアクティブにするか                                                                 |
| `detect_files`      | `[]`                                 | どのファイル名がこのモジュールをアクティブにするか                                                               |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                                               |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v0.6.0` | The version of `zig`    |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[zig]
symbol = '⚡️ '
```

## カスタムコマンド

The `custom` modules show the output of some arbitrary commands.

以下のいずれかの条件が満たされる場合に、モジュールが表示されます:

- The current directory contains a file whose name is in `detect_files`
- The current directory contains a directory whose name is in `detect_folders`
- The current directory contains a file whose extension is in `detect_extensions`
- The `when` command returns 0
- The current Operating System (std::env::consts::OS) matches with `os` field if defined.

> [!TIP]
> Multiple custom modules can be defined by using a `.`.

> [!TIP]
> The order in which custom modules are shown can be individually set by including
> `${custom.foo}` in the top level `format` (as it includes a dot, you need to use `${...}`).
> By default, the `custom` module will simply show all custom modules in the order they were defined.

> [!TIP]
> [Issue #1252](https://github.com/starship/starship/discussions/1252) contains examples of custom modules.
> 紹介されていない興味深い用例をお持ちでしたら、そちらで気軽に共有してください!

> [!WARNING]
> If `unsafe_no_escape` is enabled or prior to starship v1.20 command output is printed unescaped to the prompt.
>
> By default (`unsafe_no_escape = false`), Starship escapes shell-interpretable characters in command output and shows
> its terminal control characters as text, such as `^[` for an escape, keeping only line breaks, tabs, SGR styling
> sequences (`\e[...m`) and `http(s)` hyperlinks (`\e]8;;https://...\e\\`) as they are.
>
> When `unsafe_no_escape` is enabled, whatever output the command generates is printed unmodified in the prompt. This means if the output
> contains shell-specific interpretable sequences or terminal control sequences, they could be interpreted on display.
> Depending on the shell, this can mean that e.g. strings enclosed by backticks are executed by the shell.
> Such sequences are usually shell specific, e.g. you can write a command module that writes bash sequences,
> e.g. `\h`, but this module will not work in a fish or zsh shell.
>
> Format strings can also contain shell specific prompt sequences, e.g.
> [Bash](https://www.gnu.org/software/bash/manual/html_node/Controlling-the-Prompt.html),
> [Zsh](https://zsh.sourceforge.io/Doc/Release/Prompt-Expansion.html).

### オプション

| オプション               | デフォルト                           | 説明                                                                                                                                                                                                                                                                                        |
| ------------------- | ------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `command`           | `''`                            | その出力が表示されるコマンド。コマンドはシェルの標準入力に渡されます。                                                                                                                                                                                                                                                       |
| `when`              | `false`                         | Either a boolean value (`true` or `false`, without quotes) or a string shell command used as a condition to show the module. In case of a string, the module will be shown if the `shell` returns a `0` status code from executing it. |
| `require_repo`      | `false`                         | If `true`, the module will only be shown in paths containing a (git) repository. 他のオプションが指定されていない場合、このオプション単体では表示条件として不十分です。                                                                                                                           |
| `shell`             |                                 | [この表の下を参照してください](#custom-command-shell)                                                                                                                                                                                                                                                   |
| `説明`                | `'<custom config>'`             | The description of the module that is shown when running `starship explain`.                                                                                                                                                                                              |
| `unsafe_no_escape`  | `false`                         | When set, command output is not escaped of characters that could be interpreted by the shell, and keeps its terminal control characters.                                                                                                                                  |
| `detect_files`      | `[]`                            | 表示条件として確認する作業ディレクトリ内のファイル名を指定します。                                                                                                                                                                                                                                                         |
| `detect_folders`    | `[]`                            | 表示条件として確認する作業ディレクトリ内のディレクトリ名を指定します。                                                                                                                                                                                                                                                       |
| `detect_extensions` | `[]`                            | 表示条件として確認する作業ディレクトリ内のファイルの拡張子を指定します。                                                                                                                                                                                                                                                      |
| `記号`                | `''`                            | コマンド出力の前に表示される記号です。                                                                                                                                                                                                                                                                       |
| `style`             | `'bold green'`                  | モジュールのスタイルです。                                                                                                                                                                                                                                                                             |
| `format`            | `'[$symbol($output )]($style)'` | module のフォーマットです。                                                                                                                                                                                                                                                                         |
| `disabled`          | `false`                         | Disables this `custom` module.                                                                                                                                                                                                                                            |
| `os`                |                                 | モジュールが表示されるオペレーティングシステムの名前 (unix, linux, macos, windows, ...)。 ) [See possible values](https://doc.rust-lang.org/std/env/consts/constant.OS.html).                                                     |
| `use_stdin`         |                                 | シェルに対してコマンドを標準出力を介して指定するか引数を介して指定するかの振る舞い上書きするおまけの boolen 値の設定です。指定がない場合、(cmd, nushell などのようにシェルのサポート外でない限り) 標準入力が既定で使われます。設定するとシェル固有の引数処理を無効にします。                                                                                                                     |
| `ignore_timeout`    | `false`                         | Ignore global `command_timeout` setting and keep running external commands, no matter how long they take.                                                                                                                                                                 |

### 変数

| 変数      | 説明                                     |
| ------- | -------------------------------------- |
| output  | The output of `command` run in `shell` |
| symbol  | オプション `symbol` の値をミラーする                |
| style\* | オプション `style` の値をミラーする                 |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

#### Custom command shell {#custom-command-shell}

`shell` accepts a non-empty list of strings, where:

- 最初の文字列は、コマンドを実行するために使用するシェルへのパスです。
- その他の文字列は引数としてシェルに渡されます。

未設定の場合は、最初に STARSHIP_SHELL に対して、そして Linux では 'sh' に、Windowsでは 'cmd / C' に対してフォールバックが試みられます。

The `command` (and `when`, if applicable) will be passed in on stdin.

If `shell` is not given or only contains one element and Starship detects PowerShell will be used,
the following arguments will automatically be added: `-NoProfile -Command -`.
If `shell` is not given or only contains one element and Starship detects Cmd will be used,
the following argument will automatically be added: `/C` and `stdin` will be set to `false`.
If `shell` is not given or only contains one element and Starship detects Nushell will be used,
the following arguments will automatically be added: `-c` and `stdin` will be set to `false`.
この動作は、シェルに明示的に引数を渡すことで回避できます。例:

```toml
shell = ['pwsh', '-Command', '-']
```

> [!WARNING]
> Make sure your custom shell configuration exits gracefully
>
> If you set a custom command, make sure that the default Shell used by starship
> will properly execute the command with a graceful exit (via the `shell`
> option).
>
> For example, PowerShell requires the `-Command` parameter to execute a one
> liner. このパラメータを省略すると、呼び出されたシェルが初期化のために再帰的に Starship を呼び出し、その Starship が再びカスタムコマンドを実行することによって、無限ループになる可能性があります。
>
> Parameters similar to `-NoProfile` in PowerShell are recommended for other
> shells as well to avoid extra loading time of a custom profile on every
> starship invocation.
>
> 現在、シェルと適切なパラメータの自動検出は実装されていますが、すべてのシェルがカバーされているとは限りません。
> [Please open an issue](https://github.com/starship/starship/issues/new/choose)
> with shell details and starship configuration if you hit such scenario.

### 設定例

```toml
# ~/.config/starship.toml

[custom.foo]
command = 'echo foo' # コマンドの出力を表示する
detect_files = ['foo'] # フィルター。ワイルドカードは非対応
when = ''' test "$HOME" = "$PWD" '''
format = ' transcending [$output]($style)'

[custom.time]
command = 'time /T'
detect_extensions = ['pst'] # *.pst ファイルを選択
shell = ['pwsh.exe', '-NoProfile', '-Command', '-']

[custom.time-as-arg]
command = 'time /T'
detect_extensions = ['pst'] # *.pst ファイルを選択
shell = ['pwsh.exe', '-NoProfile', '-Command']
use_stdin = false
```
