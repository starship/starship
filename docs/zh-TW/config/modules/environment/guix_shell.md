# Guix-shell

The `guix_shell` module shows the [guix-shell](https://guix.gnu.org/manual/devel/en/html_node/Invoking-guix-shell.html) environment.
The module will be shown when inside a guix-shell environment.

### 選項

| 選項         | 預設                         | 說明                                                     |
| ---------- | -------------------------- | ------------------------------------------------------ |
| `format`   | `'via [$symbol]($style) '` | 此模組的格式。                                                |
| `符號`       | `'🐃 '`                    | A format string representing the symbol of guix-shell. |
| `style`    | `'yellow bold'`            | 這個模組的風格。                                               |
| `disabled` | `false`                    | Disables the `guix_shell` module.                      |

### 變數

| 變數      | 範例 | 說明                 |
| ------- | -- | ------------------ |
| symbol  |    | 對應 `symbol` 選項的設定值 |
| style\* |    | 對應 `style` 選項的設定值  |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[guix_shell]
disabled = true
format = 'via [🐂](yellow bold) '
```
