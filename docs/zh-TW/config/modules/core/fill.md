# Fill

The `fill` module fills any extra space on the line with a symbol. If multiple `fill` modules are
present in a line they will split the space evenly between them. This is useful for aligning
other modules.

### 選項

| 選項         | 預設             | 說明                                |
| ---------- | -------------- | --------------------------------- |
| `符號`       | `'.'`          | The symbol used to fill the line. |
| `style`    | `'bold black'` | 這個模組的風格。                          |
| `disabled` | `false`        | Disables the `fill` module        |

### 範例

```toml
# ~/.config/starship.toml
format = 'AA $fill BB $fill CC'

[fill]
symbol = '-'
style = 'bold green'
```

Produces a prompt that looks like:

```
AA -------------------------------------------- BB -------------------------------------------- CC
```
