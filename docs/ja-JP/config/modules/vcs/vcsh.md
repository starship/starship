# VCSH

The `vcsh` module displays the current active [VCSH](https://github.com/RichiH/vcsh) repository.
モジュールは、現在使用中のリポジトリがある場合にのみ表示されます。

### オプション

| オプション      | デフォルト                            | 説明                          |
| ---------- | -------------------------------- | --------------------------- |
| `記号`       | `''`                             | リポジトリ名の前に表示される記号です。         |
| `style`    | `'bold yellow'`                  | モジュールのスタイルです。               |
| `format`   | `'vcsh [$symbol$repo]($style) '` | module のフォーマットです。           |
| `disabled` | `false`                          | Disables the `vcsh` module. |

### 変数

| 変数      | 設定例                                         | 説明                      |
| ------- | ------------------------------------------- | ----------------------- |
| repo    | `dotfiles` if in a VCSH repo named dotfiles | アクティブなリポジトリ名            |
| symbol  |                                             | オプション `symbol` の値をミラーする |
| style\* | `black bold dimmed`                         | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[vcsh]
format = '[🆅 $repo](bold blue) '
```
