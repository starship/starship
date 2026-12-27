# JJ Metrics

The `jj_metrics` module shows the number of added and deleted lines in the current [Jujutsu](https://docs.jj-vcs.dev/) repository.

> [!TIP]
> Jujutsu modules are not in the default `format` entry nor is JJ first in the [`vcs` module](./vcs), you can either:
>
> - Add them manually
> - Use the [`vcs` module](./vcs) (not in `format` by default) with `order = ["jj", "git", "..."]`

### オプション

| オプション                | デフォルト                                                        | 説明                                |
| -------------------- | ------------------------------------------------------------ | --------------------------------- |
| `added_style`        | `'bold green'`                                               | 追加行数のスタイルです。                      |
| `deleted_style`      | `'bold red'`                                                 | 削除行数のスタイルです。                      |
| `only_nonzero_diffs` | `true`                                                       | 変更された項目についてのみステータスを表示します。         |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | module のフォーマットです。                 |
| `disabled`           | `false`                                                      | Disables the `jj_metrics` module. |

### 変数

| 変数              | 設定例 | 説明                                          |
| --------------- | --- | ------------------------------------------- |
| added           | `1` | 現在の追加行数です。                                  |
| deleted         | `2` | 現在の削除行数です。                                  |
| added_style\*   |     | Mirrors the value of option `added_style`   |
| deleted_style\* |     | Mirrors the value of option `deleted_style` |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[jj_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
```
