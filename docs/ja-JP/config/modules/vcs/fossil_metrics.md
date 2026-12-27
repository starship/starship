# Fossil Metrics

The `fossil_metrics` module will show the number of added and deleted lines in the check-out in your current directory. 少なくとも Fossil バージョン 2.14 (2021-01-20) が必要です。

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション                | デフォルト                                                        | 説明                                    |
| -------------------- | ------------------------------------------------------------ | ------------------------------------- |
| `format`             | `'([+$added]($added_style) )([-$deleted]($deleted_style) )'` | module のフォーマットです。                     |
| `added_style`        | `'bold green'`                                               | 追加行数のスタイルです。                          |
| `deleted_style`      | `'bold red'`                                                 | 削除行数のスタイルです。                          |
| `only_nonzero_diffs` | `true`                                                       | 変更された項目についてのみステータスを表示します。             |
| `disabled`           | `true`                                                       | Disables the `fossil_metrics` module. |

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

[fossil_metrics]
added_style = 'bold blue'
format = '[+$added]($added_style)/[-$deleted]($deleted_style) '
```
