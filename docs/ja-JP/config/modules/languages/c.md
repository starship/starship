# C

The `c` module shows some information about your C compiler. By default
the module will be shown if the current directory contains a `.c` or `.h`
file.

### オプション

| オプション               | デフォルト                                                                         | 説明                                                                  |
| ------------------- | ----------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                  | モジュールのフォーマット文字列。                                                    |
| `version_format`    | `'v${raw}'`                                                                   | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'C '`                                                                        | コンパイラの詳細を表示する前に使用される記号です。                                           |
| `detect_extensions` | `['c', 'h']`                                                                  | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `[]`                                                                          | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                                                          | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `commands`          | `[ [ 'cc', '--version' ], [ 'gcc', '--version' ], [ 'clang', '--version' ] ]` | コンパイラを検出する方法                                                        |
| `style`             | `'bold 149'`                                                                  | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                                                       | Disables the `c` module.                                            |

### 変数

| 変数      | 設定例    | 説明                      |
| ------- | ------ | ----------------------- |
| name    | clang  | コンパイラ名                  |
| version | 13.0.0 | コンパイラのバージョン             |
| symbol  |        | オプション `symbol` の値をミラーする |
| style   |        | オプション `style` の値をミラーする  |

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycc', '--version']`. Starship will try executing each command until one succeeds.

If a C compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### 設定例

```toml
# ~/.config/starship.toml

[c]
format = 'via [$name $version]($style)'
```
