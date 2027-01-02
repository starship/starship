# Sudo

The `sudo` module displays if sudo credentials are currently cached.
モジュールは資格情報がキャッシュされている場合にのみ表示されます。

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション              | デフォルト                    | 説明                                                                          |
| ------------------ | ------------------------ | --------------------------------------------------------------------------- |
| `format`           | `'[as $symbol]($style)'` | モジュールのフォーマットです。                                                             |
| `記号`               | `'🧙 '`                  | 資格情報がキャッシュされたときに表示されるシンボルです。                                                |
| `style`            | `'bold blue'`            | モジュールのスタイルです。                                                               |
| `allow_windows`    | `false`                  | Windows にはデフォルトで sudo がないため、既定で無効になります。                                     |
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
# On windows
# $HOME\.config\starship\config.toml

[sudo]
allow_windows = true
disabled = false
```
