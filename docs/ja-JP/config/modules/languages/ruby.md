# Ruby

By default the `ruby` module shows the currently installed version of [Ruby](https://www.ruby-lang.org/).
次の条件のいずれかが満たされると、モジュールが表示されます:

- The current directory contains a `Gemfile` file
- The current directory contains a `.ruby-version` file
- The current directory contains a `.rb` file
- The environment variables `RUBY_VERSION` or `RBENV_VERSION` are set

Starship gets the current Ruby version by running `ruby -v`.

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'💎 '`                              | Rubyのシンボルを表すフォーマット文字列.                                              |
| `detect_extensions` | `['rb']`                             | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['Gemfile', '.ruby-version']`       | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `detect_variables`  | `['RUBY_VERSION', 'RBENV_VERSION']`  | Which environment variables should trigger this module.             |
| `style`             | `'bold red'`                         | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                              | Disables the `ruby` module.                                         |

### 変数

| 変数      | 設定例      | 説明                                          |
| ------- | -------- | ------------------------------------------- |
| version | `v2.5.1` | The version of `ruby`                       |
| symbol  |          | オプション `symbol` の値をミラーする                     |
| style\* |          | オプション `style` の値をミラーする                      |
| gemset  | `test`   | Optional, gets the current RVM gemset name. |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[ruby]
symbol = '🔺 '
```
