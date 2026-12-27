# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### オプション

| オプション      | デフォルト                         | 説明                                                           |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `記号`       | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | モジュールのスタイルです。                                                |
| `format`   | `'[$symbol($name )]($style)'` | module のフォーマットです。                                            |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### 変数

| 変数      | 設定例         | 説明                           |
| ------- | ----------- | ---------------------------- |
| name    | `localhost` | The name of the NATS context |
| symbol  |             | オプション `symbol` の値をミラーする      |
| style\* |             | オプション `style` の値をミラーする       |

### 設定例

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
