# 設定

To get started configuring starship, create the following file: `~/.config/starship/config.toml` (or `$XDG_CONFIG_HOME/starship/config.toml` if `XDG_CONFIG_HOME` is set).

```sh
mkdir -p ~/.config/starship && touch ~/.config/starship/config.toml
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

Starship searches for its configuration file in the following order on all platforms (including Linux, macOS, and Windows):

1. `$STARSHIP_CONFIG` (if set, Starship will only use this path and will not fall back)
2. `$XDG_CONFIG_HOME/starship/config.toml` (if `XDG_CONFIG_HOME` is set to an absolute path), otherwise `~/.config/starship/config.toml`
3. `~/.config/starship.toml` (legacy fallback)

You can override the configuration file location with the `STARSHIP_CONFIG` environment variable:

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

By default, starship logs warnings and errors into `$XDG_CACHE_HOME/starship/session_${STARSHIP_SESSION_KEY}.log` (if `XDG_CACHE_HOME` is set to an absolute path), or `~/.cache/starship/session_${STARSHIP_SESSION_KEY}.log` otherwise, on all platforms, where the session key corresponds to an instance of your terminal.
This, however, can be changed using the `STARSHIP_CACHE` environment variable:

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
