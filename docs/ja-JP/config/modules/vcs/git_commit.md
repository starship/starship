# Git コミット

The `git_commit` module shows the current commit hash and also the tag (if any) of the repo in your current directory.

### オプション

| オプション                | デフォルト                        | 説明                                                      |
| -------------------- | ---------------------------- | ------------------------------------------------------- |
| `commit_hash_length` | `7`                          | 表示される git コミットハッシュの長さ。                                  |
| `format`             | `'[\($hash$tag\)]($style) '` | module のフォーマットです。                                       |
| `style`              | `'bold green'`               | モジュールのスタイルです。                                           |
| `only_detached`      | `true`                       | Only show git commit hash when in detached `HEAD` state |
| `tag_disabled`       | `true`                       | Disables showing tag info in `git_commit` module.       |
| `tag_max_candidates` | `0`                          | タグ表示で考慮するコミットの数。既定では完全一致のみ許可します。                        |
| `tag_symbol`         | `' 🏷  '`                    | 表示される情報の前に追加されるタグシンボル                                   |
| `disabled`           | `false`                      | Disables the `git_commit` module.                       |

### 変数

| 変数      | 設定例       | 説明                     |
| ------- | --------- | ---------------------- |
| hash    | `b703eb3` | 現在の git コミットハッシュ       |
| tag     | `v1.0.0`  | タグ情報の表示が有効の場合のタグ名。     |
| style\* |           | オプション `style` の値をミラーする |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[git_commit]
commit_hash_length = 4
tag_symbol = '🔖 '
```
