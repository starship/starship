# Guix-shell

The `guix_shell` module shows the [guix-shell](https://guix.gnu.org/manual/devel/en/html_node/Invoking-guix-shell.html) environment.
このモジュールは、 guix-shell 環境内にあるときに表示されます。

### オプション

| オプション      | デフォルト                      | 説明                                |
| ---------- | -------------------------- | --------------------------------- |
| `format`   | `'via [$symbol]($style) '` | module のフォーマットです。                 |
| `記号`       | `'🐃 '`                    | Guix-shell のシンボルを表すフォーマット文字列。     |
| `style`    | `'yellow bold'`            | モジュールのスタイルです。                     |
| `disabled` | `false`                    | Disables the `guix_shell` module. |

### 変数

| 変数      | 設定例 | 説明                      |
| ------- | --- | ----------------------- |
| symbol  |     | オプション `symbol` の値をミラーする |
| style\* |     | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[guix_shell]
disabled = true
format = 'via [🐂](yellow bold) '
```
