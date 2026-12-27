# Fossil Branch

The `fossil_branch` module shows the name of the active branch of the check-out in your current directory.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                            | 説明                                                                     |
| ------------------- | -------------------------------- | ---------------------------------------------------------------------- |
| `format`            | `'on [$symbol$branch]($style) '` | module のフォーマットです。 Use `'$branch'` to refer to the current branch name. |
| `記号`                | `' '`                           | 現在のディレクトリのチェックアウトのブランチ名の前に使用されるシンボルです。                                 |
| `style`             | `'bold purple'`                  | モジュールのスタイルです。                                                          |
| `truncation_length` | `2^63 - 1`                       | Truncates a Fossil branch name to `N` graphemes                        |
| `truncation_symbol` | `'…'`                            | ブランチ名が切り捨てられていることを示すための記号です。 You can use `''` for no symbol.           |
| `disabled`          | `true`                           | Disables the `fossil_branch` module.                                   |

### 変数

| 変数      | 設定例     | 説明                      |
| ------- | ------- | ----------------------- |
| branch  | `trunk` | アクティブな Fossil ブランチ      |
| symbol  |         | オプション `symbol` の値をミラーする |
| style\* |         | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[fossil_branch]
symbol = '🦎 '
truncation_length = 4
truncation_symbol = ''
```
