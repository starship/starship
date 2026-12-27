# Guix-shell

The `guix_shell` module shows the [guix-shell](https://guix.gnu.org/manual/devel/en/html_node/Invoking-guix-shell.html) environment.
The module will be shown when inside a guix-shell environment.

### Opsi

| Opsi       | Bawaan                     | Deskripsi                                              |
| ---------- | -------------------------- | ------------------------------------------------------ |
| `format`   | `'via [$symbol]($style) '` | Format dari modul.                                     |
| `symbol`   | `'🐃 '`                    | A format string representing the symbol of guix-shell. |
| `style`    | `'yellow bold'`            | Gaya penataan untuk modul.                             |
| `disabled` | `false`                    | Disables the `guix_shell` module.                      |

### Variabel

| Variabel | Contoh | Deskripsi                        |
| -------- | ------ | -------------------------------- |
| symbol   |        | Menyalin nilai dari opsi `style` |
| style\*  |        | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[guix_shell]
disabled = true
format = 'via [🐂](yellow bold) '
```
