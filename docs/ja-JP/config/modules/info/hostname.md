# ホスト名

The `hostname` module shows the system hostname.

### オプション

| オプション             | デフォルト                                  | 説明                                                                                                                         |
| ----------------- | -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `ssh_only`        | `true`                                 | SSHセッションに接続されている場合にのみホスト名を表示します。                                                                                           |
| `ssh_symbol`      | `'🌐 '`                                | SSH セッションに接続しているときのシンボルを表すフォーマット文字列。                                                                                       |
| `trim_at`         | `'.'`                                  | この文字が最初にマッチするまでをホスト名と認識します。 `'.'` will stop after the first dot. `''` will disable any truncation.                         |
| `detect_env_vars` | `[]`                                   | このモジュールを活性化する環境変数。                                                                                                         |
| `format`          | `'[$ssh_symbol$hostname]($style) in '` | module のフォーマットです。                                                                                                          |
| `style`           | `'bold dimmed green'`                  | モジュールのスタイルです。                                                                                                              |
| `disabled`        | `false`                                | Disables the `hostname` module.                                                                                            |
| `aliases`         | `{}`                                   | Translate system hostnames to something else. If `trim_at` is specified, only the first part will be matched and replaced. |

### 変数

| 変数         | 設定例        | 説明                       |
| ---------- | ---------- | ------------------------ |
| hostname   | `computer` | コンピュータのホスト名です。           |
| style\*    |            | オプション `style` の値をミラーする   |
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
