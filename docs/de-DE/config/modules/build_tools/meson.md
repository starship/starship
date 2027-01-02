# Meson

The `meson` module shows the current Meson developer environment status.

The Meson project name is displayed when `$MESON_DEVENV` is set to `1` and `$MESON_PROJECT_NAME` is non-empty.

### Optionen

| Option              | Standartwert                       | Beschreibung                                                                              |
| ------------------- | ---------------------------------- | ----------------------------------------------------------------------------------------- |
| `truncation_length` | `2^32 - 1`                         | Truncates a project name to `N` graphemes.                                                |
| `truncation_symbol` | `'…'`                              | The symbol used to indicate a project name was truncated. You can use `''` for no symbol. |
| `format`            | `'via [$symbol$project]($style) '` | Das Format für das Modul.                                                                 |
| `Symbol`            | `'⬢ '`                             | The symbol used before displaying the project name.                                       |
| `style`             | `'blue bold'`                      | Stil für dieses Modul.                                                                    |
| `disabled`          | `false`                            | Disables the `meson` module.                                                              |

### Variables

| Variable | Beispiel   | Beschreibung                          |
| -------- | ---------- | ------------------------------------- |
| project  | `starship` | The current Meson project name        |
| Symbol   | `🐏`       | Spiegelt den Wert der Option `symbol` |
| style\*  |            | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[meson]
disabled = false
truncation_symbol = '--'
symbol = ' '
style = 'bold dimmed green'
```
