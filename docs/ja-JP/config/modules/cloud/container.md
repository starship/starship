# コンテナ

The `container` module displays a symbol and container name, if inside a container.

### オプション

| オプション      | デフォルト                            | 説明                               |
| ---------- | -------------------------------- | -------------------------------- |
| `記号`       | `'⬢'`                            | コンテナ内にいる場合、このシンボルが表示されます。        |
| `style`    | `'bold red dimmed'`              | モジュールのスタイルです。                    |
| `format`   | `'[$symbol \[$name\]]($style) '` | module のフォーマットです。                |
| `disabled` | `false`                          | Disables the `container` module. |

### 変数

| 変数      | 設定例                 | 説明                      |
| ------- | ------------------- | ----------------------- |
| name    | `fedora-toolbox:35` | コンテナ名                   |
| symbol  |                     | オプション `symbol` の値をミラーする |
| style\* |                     | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
