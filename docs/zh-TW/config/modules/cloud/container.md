# 容器

The `container` module displays a symbol and container name, if inside a container.

### 選項

| 選項         | 預設                               | 說明                               |
| ---------- | -------------------------------- | -------------------------------- |
| `符號`       | `'⬢'`                            | 在容器內所顯示的符號                       |
| `style`    | `'bold red dimmed'`              | 這個模組的風格。                         |
| `format`   | `'[$symbol \[$name\]]($style) '` | 此模組的格式。                          |
| `disabled` | `false`                          | Disables the `container` module. |

### 變數

| 變數      | 範例                  | 說明                 |
| ------- | ------------------- | ------------------ |
| name    | `fedora-toolbox:35` | 容器的名稱              |
| symbol  |                     | 對應 `symbol` 選項的設定值 |
| style\* |                     | 對應 `style` 選項的設定值  |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
