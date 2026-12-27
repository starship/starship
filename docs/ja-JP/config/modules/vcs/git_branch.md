# Git Branch

The `git_branch` module shows the active branch of the repo in your current directory.

### オプション

| オプション                | デフォルト                                             | 説明                                                                                |
| -------------------- | ------------------------------------------------- | --------------------------------------------------------------------------------- |
| `always_show_remote` | `false`                                           | ローカルブランチ名と等しい場合でも、リモート追跡ブランチ名を表示します。                                              |
| `format`             | `'on [$symbol$branch(:$remote_branch)]($style) '` | module のフォーマットです。 Use `'$branch'` to refer to the current branch name.            |
| `記号`                 | `' '`                                            | gitブランチのシンボルを表すフォーマット文字列。                                                         |
| `style`              | `'bold purple'`                                   | モジュールのスタイルです。                                                                     |
| `truncation_length`  | `2^63 - 1`                                        | Truncates a git branch to `N` graphemes.                                          |
| `truncation_symbol`  | `'…'`                                             | ブランチ名が切り捨てられていることを示すための記号です。 You can use `''` for no symbol.                      |
| `only_attached`      | `false`                                           | Only show the branch name when not in a detached `HEAD` state.                    |
| `ignore_branches`    | `[]`                                              | 表示しない名前のリスト。 'master' や 'main' に対して有用です。                                          |
| `ignore_remotes`     | `[]`                                              | A list of remotes to avoid displaying. Useful for 'origin' or fetch-only remotes. |
| `ignore_bare_repo`   | `false`                                           | Do not show when in a bare repo.                                                  |
| `disabled`           | `false`                                           | Disables the `git_branch` module.                                                 |

### 変数

| 変数            | 設定例      | 説明                                                                                                     |
| ------------- | -------- | ------------------------------------------------------------------------------------------------------ |
| branch        | `master` | The current branch name, falls back to `HEAD` if there's no current branch (e.g. git detached `HEAD`). |
| remote_name   | `origin` | リモート名                                                                                                  |
| remote_branch | `master` | The name of the branch tracked on `remote_name`.                                                       |
| symbol        |          | オプション `symbol` の値をミラーする                                                                                |
| style\*       |          | オプション `style` の値をミラーする                                                                                 |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[git_branch]
symbol = '🌱 '
truncation_length = 4
truncation_symbol = ''
ignore_branches = ['master', 'main']
ignore_remotes = ['origin', 'upstream']
```
