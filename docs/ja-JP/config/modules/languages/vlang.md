# V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### オプション

| オプション               | デフォルト                                        | 説明                                                                  |
| ------------------- | -------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`         | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                                  | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'V '`                                       | V のシンボルを表すフォーマット文字列                                                 |
| `detect_extensions` | `['v']`                                      | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                         | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'blue bold'`                                | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                      | Disables the `vlang` module.                                        |

### 変数

| 変数      | 設定例    | 説明                      |
| ------- | ------ | ----------------------- |
| version | `v0.2` | The version of `v`      |
| symbol  |        | オプション `symbol` の値をミラーする |
| style\* |        | オプション `style` の値をミラーする  |

### 設定例

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```
