# Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### オプション

| オプション      | デフォルト                           | 説明                                                                |
| ---------- | ------------------------------- | ----------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | module のフォーマットです。                                                 |
| `記号`       | `'🛜 '`                         | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`            | モジュールのスタイルです。                                                     |
| `disabled` | `false`                         | Disables the `netns` module.                                      |

### 変数

| 変数      | 設定例        | 説明                                        |
| ------- | ---------- | ----------------------------------------- |
| name    | `my-netns` | The name of the current network namespace |
| symbol  |            | オプション `symbol` の値をミラーする                   |
| style\* |            | オプション `style` の値をミラーする                    |

### 設定例

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```
