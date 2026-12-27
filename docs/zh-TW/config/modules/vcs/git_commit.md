# Git 提交

The `git_commit` module shows the current commit hash and also the tag (if any) of the repo in your current directory.

### 選項

| 選項                   | 預設                           | 說明                                                                                   |
| -------------------- | ---------------------------- | ------------------------------------------------------------------------------------ |
| `commit_hash_length` | `7`                          | The length of the displayed git commit hash.                                         |
| `format`             | `'[\($hash$tag\)]($style) '` | 此模組的格式。                                                                              |
| `style`              | `'bold green'`               | 這個模組的風格。                                                                             |
| `only_detached`      | `true`                       | Only show git commit hash when in detached `HEAD` state                              |
| `tag_disabled`       | `true`                       | Disables showing tag info in `git_commit` module.                                    |
| `tag_max_candidates` | `0`                          | How many commits to consider for tag display. The default only allows exact matches. |
| `tag_symbol`         | `' 🏷  '`                    | Tag symbol prefixing the info shown                                                  |
| `disabled`           | `false`                      | Disables the `git_commit` module.                                                    |

### 變數

| 變數      | 範例        | 說明                                           |
| ------- | --------- | -------------------------------------------- |
| hash    | `b703eb3` | The current git commit hash                  |
| tag     | `v1.0.0`  | The tag name if showing tag info is enabled. |
| style\* |           | 對應 `style` 選項的設定值                            |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[git_commit]
commit_hash_length = 4
tag_symbol = '🔖 '
```
