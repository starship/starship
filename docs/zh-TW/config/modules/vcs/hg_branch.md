# Mercurial Branch

The `hg_branch` module shows the active branch and topic of the repo in your current directory.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### 選項

| 選項                  | 預設                                        | 說明                                                                                           |
| ------------------- | ----------------------------------------- | -------------------------------------------------------------------------------------------- |
| `符號`                | `' '`                                    | The symbol used before the hg bookmark or branch name of the repo in your current directory. |
| `style`             | `'bold purple'`                           | 這個模組的風格。                                                                                     |
| `format`            | `'on [$symbol$branch(:$topic)]($style) '` | 此模組的格式。                                                                                      |
| `truncation_length` | `2^63 - 1`                                | Truncates the hg branch / topic name to `N` graphemes                                        |
| `truncation_symbol` | `'…'`                                     | 用來指示分支名稱被縮減的符號。                                                                              |
| `disabled`          | `true`                                    | Disables the `hg_branch` module.                                                             |

### 變數

| 變數      | 範例        | 說明                          |
| ------- | --------- | --------------------------- |
| branch  | `master`  | The active mercurial branch |
| topic   | `feature` | The active mercurial topic  |
| symbol  |           | 對應 `symbol` 選項的設定值          |
| style\* |           | 對應 `style` 選項的設定值           |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[hg_branch]
format = 'on [🌱 $branch](bold purple)'
truncation_length = 4
truncation_symbol = ''
```
