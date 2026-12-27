# Crystal

The `crystal` module shows the currently installed version of [Crystal](https://crystal-lang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `shard.yml` file
- The current directory contains a `.cr` file

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `記号`                | `'🔮 '`                              | Crystalのバージョンを表示する前に使用される記号です。                                      |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `style`             | `'bold red'`                         | モジュールのスタイルです。                                                       |
| `detect_extensions` | `['cr']`                             | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['shard.yml']`                      | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `disabled`          | `false`                              | Disables the `crystal` module.                                      |

### 変数

| 変数      | 設定例       | 説明                       |
| ------- | --------- | ------------------------ |
| version | `v0.32.1` | The version of `crystal` |
| symbol  |           | オプション `symbol` の値をミラーする  |
| style\* |           | オプション `style` の値をミラーする   |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[crystal]
format = 'via [✨ $version](bold blue) '
```
