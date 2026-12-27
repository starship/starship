# Network Namespace

The `netns` module shows the current network namespace.
This uses `ip netns identify` to get the network namespace, so only network namespaces mounted at `/var/run/netns` will be detected.

### 選項

| 選項         | 預設                              | 說明                                                                |
| ---------- | ------------------------------- | ----------------------------------------------------------------- |
| `format`   | `'[$symbol \[$name\]]($style)'` | 此模組的格式。                                                           |
| `符號`       | `'🛜 '`                         | The symbol used before the network namespace (defaults to empty). |
| `style`    | `'blue bold dimmed'`            | 這個模組的風格。                                                          |
| `disabled` | `false`                         | Disables the `netns` module.                                      |

### 變數

| 變數      | 範例         | 說明                                        |
| ------- | ---------- | ----------------------------------------- |
| name    | `my-netns` | The name of the current network namespace |
| symbol  |            | 對應 `symbol` 選項的設定值                        |
| style\* |            | 對應 `style` 選項的設定值                         |

### 範例

```toml
# ~/.config/starship.toml

[netns]
style = 'bold yellow'
symbol = '🌐 '
```
