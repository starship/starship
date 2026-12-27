# VCSH

The `vcsh` module displays the current active [VCSH](https://github.com/RichiH/vcsh) repository.
The module will be shown only if a repository is currently in use.

### 選項

| 選項         | 預設                               | 說明                                                     |
| ---------- | -------------------------------- | ------------------------------------------------------ |
| `符號`       | `''`                             | The symbol used before displaying the repository name. |
| `style`    | `'bold yellow'`                  | 這個模組的風格。                                               |
| `format`   | `'vcsh [$symbol$repo]($style) '` | 此模組的格式。                                                |
| `disabled` | `false`                          | Disables the `vcsh` module.                            |

### 變數

| 變數      | 範例                                          | 說明                         |
| ------- | ------------------------------------------- | -------------------------- |
| repo    | `dotfiles` if in a VCSH repo named dotfiles | The active repository name |
| symbol  |                                             | 對應 `symbol` 選項的設定值         |
| style\* | `black bold dimmed`                         | 對應 `style` 選項的設定值          |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[vcsh]
format = '[🆅 $repo](bold blue) '
```
