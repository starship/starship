# Meson

The `meson` module shows the current Meson developer environment status.

The Meson project name is displayed when `$MESON_DEVENV` is set to `1` and `$MESON_PROJECT_NAME` is non-empty.

### Opsi

| Opsi                | Bawaan                             | Deskripsi                                                                                 |
| ------------------- | ---------------------------------- | ----------------------------------------------------------------------------------------- |
| `truncation_length` | `2^32 - 1`                         | Truncates a project name to `N` graphemes.                                                |
| `truncation_symbol` | `'…'`                              | The symbol used to indicate a project name was truncated. You can use `''` for no symbol. |
| `format`            | `'via [$symbol$project]($style) '` | Format dari modul.                                                                        |
| `symbol`            | `'⬢ '`                             | The symbol used before displaying the project name.                                       |
| `style`             | `'blue bold'`                      | Gaya penataan untuk modul.                                                                |
| `disabled`          | `false`                            | Disables the `meson` module.                                                              |

### Variabel

| Variabel | Contoh     | Deskripsi                        |
| -------- | ---------- | -------------------------------- |
| project  | `starship` | The current Meson project name   |
| symbol   | `🐏`       | Menyalin nilai dari opsi `style` |
| style\*  |            | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[meson]
disabled = false
truncation_symbol = '--'
symbol = ' '
style = 'bold dimmed green'
```
