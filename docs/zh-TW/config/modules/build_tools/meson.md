# Meson

The `meson` module shows the current Meson developer environment status.

The Meson project name is displayed when `$MESON_DEVENV` is set to `1` and `$MESON_PROJECT_NAME` is non-empty.

### 選項

| 選項                  | 預設                                 | 說明                                                                                        |
| ------------------- | ---------------------------------- | ----------------------------------------------------------------------------------------- |
| `truncation_length` | `2^32 - 1`                         | Truncates a project name to `N` graphemes.                                                |
| `truncation_symbol` | `'…'`                              | The symbol used to indicate a project name was truncated. You can use `''` for no symbol. |
| `format`            | `'via [$symbol$project]($style) '` | 此模組的格式。                                                                                   |
| `符號`                | `'⬢ '`                             | The symbol used before displaying the project name.                                       |
| `style`             | `'blue bold'`                      | 這個模組的風格。                                                                                  |
| `disabled`          | `false`                            | Disables the `meson` module.                                                              |

### 變數

| 變數      | 範例         | 說明                             |
| ------- | ---------- | ------------------------------ |
| project | `starship` | The current Meson project name |
| symbol  | `🐏`       | 對應 `symbol` 選項的設定值             |
| style\* |            | 對應 `style` 選項的設定值              |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[meson]
disabled = false
truncation_symbol = '--'
symbol = ' '
style = 'bold dimmed green'
```
