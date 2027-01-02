# Sudo

The `sudo` module displays if sudo credentials are currently cached.
The module will only be shown if credentials are cached.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opsi

| Opsi               | Bawaan                   | Deskripsi                                                                   |
| ------------------ | ------------------------ | --------------------------------------------------------------------------- |
| `format`           | `'[as $symbol]($style)'` | The format of the module                                                    |
| `symbol`           | `'🧙 '`                  | The symbol displayed when credentials are cached                            |
| `style`            | `'bold blue'`            | Gaya penataan untuk modul.                                                  |
| `allow_windows`    | `false`                  | Since windows has no default sudo, default is disabled.                     |
| `disabled`         | `true`                   | Disables the `sudo` module.                                                 |
| `use_legacy_check` | `false`                  | Uses the legacy sudo check for compatibility with older versions of `sudo`. |

### Variabel

| Variabel | Contoh | Deskripsi                        |
| -------- | ------ | -------------------------------- |
| symbol   |        | Menyalin nilai dari opsi `style` |
| style\*  |        | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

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
