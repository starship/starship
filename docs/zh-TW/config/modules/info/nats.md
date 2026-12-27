# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### 選項

| 選項         | 預設                            | 說明                                                           |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `符號`       | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | 這個模組的風格。                                                     |
| `format`   | `'[$symbol($name )]($style)'` | 此模組的格式。                                                      |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### 變數

| 變數      | 範例          | 說明                           |
| ------- | ----------- | ---------------------------- |
| name    | `localhost` | The name of the NATS context |
| symbol  |             | 對應 `symbol` 選項的設定值           |
| style\* |             | 對應 `style` 選項的設定值            |

### 範例

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
