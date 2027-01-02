# Sudo

The `sudo` module displays if sudo credentials are currently cached.
The module will only be shown if credentials are cached.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項                 | 預設                       | 說明                                                                          |
| ------------------ | ------------------------ | --------------------------------------------------------------------------- |
| `format`           | `'[as $symbol]($style)'` | 此模組的格式                                                                      |
| `符號`               | `'🧙 '`                  | The symbol displayed when credentials are cached                            |
| `style`            | `'bold blue'`            | 這個模組的風格。                                                                    |
| `allow_windows`    | `false`                  | Since windows has no default sudo, default is disabled.                     |
| `disabled`         | `true`                   | Disables the `sudo` module.                                                 |
| `use_legacy_check` | `false`                  | Uses the legacy sudo check for compatibility with older versions of `sudo`. |

### 變數

| 變數      | 範例 | 說明                 |
| ------- | -- | ------------------ |
| symbol  |    | 對應 `symbol` 選項的設定值 |
| style\* |    | 對應 `style` 選項的設定值  |

\*: 此變數僅能用於 style 字串的一部分

### 範例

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
