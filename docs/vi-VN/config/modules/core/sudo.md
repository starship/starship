# Sudo

The `sudo` module displays if sudo credentials are currently cached.
The module will only be shown if credentials are cached.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Các tuỳ chọn

| Tuỳ chọn           | Mặc định                 | Mô tả                                                                       |
| ------------------ | ------------------------ | --------------------------------------------------------------------------- |
| `format`           | `'[as $symbol]($style)'` | The format of the module                                                    |
| `symbol`           | `'🧙 '`                  | The symbol displayed when credentials are cached                            |
| `style`            | `'bold blue'`            | Kiểu cho module.                                                            |
| `allow_windows`    | `false`                  | Since windows has no default sudo, default is disabled.                     |
| `disabled`         | `true`                   | Disables the `sudo` module.                                                 |
| `use_legacy_check` | `false`                  | Uses the legacy sudo check for compatibility with older versions of `sudo`. |

### Các biến

| Biến    | Ví dụ | Mô tả                      |
| ------- | ----- | -------------------------- |
| symbol  |       | Giá trị ghi đè của `style` |
| style\* |       | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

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
