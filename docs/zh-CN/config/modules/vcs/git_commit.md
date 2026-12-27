# Git Commit

The `git_commit` module shows the current commit hash and also the tag (if any) of the repo in your current directory.

### 配置项

| 选项                   | 默认值                          | 描述                                                                                   |
| -------------------- | ---------------------------- | ------------------------------------------------------------------------------------ |
| `commit_hash_length` | `7`                          | 显示的 git 提交哈希值的长度。                                                                    |
| `format`             | `'[\($hash$tag\)]($style) '` | 组件格式化模板。                                                                             |
| `style`              | `'bold green'`               | 此组件的样式。                                                                              |
| `only_detached`      | `true`                       | Only show git commit hash when in detached `HEAD` state                              |
| `tag_disabled`       | `true`                       | Disables showing tag info in `git_commit` module.                                    |
| `tag_max_candidates` | `0`                          | How many commits to consider for tag display. The default only allows exact matches. |
| `tag_symbol`         | `' 🏷  '`                    | Tag symbol prefixing the info shown                                                  |
| `disabled`           | `false`                      | 禁用 `git_commit` 组件。                                                                  |

### 变量

| 字段      | 示例        | 描述                                           |
| ------- | --------- | -------------------------------------------- |
| hash    | `b703eb3` | The current git commit hash                  |
| tag     | `v1.0.0`  | The tag name if showing tag info is enabled. |
| style\* |           | Mirrors the value of option `style`          |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

```toml
# ~/.config/starship.toml

[git_commit]
commit_hash_length = 4
tag_symbol = '🔖 '
```
