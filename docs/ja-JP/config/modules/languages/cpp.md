# CPP

The `cpp` module shows some information about your `C++` compiler. When enabled,
the module will be shown if the current directory contains a `.cpp`, `.hpp`, or other `C++`-related files.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                                                                            | 説明                                                                  |
| ------------------- | -------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                     | モジュールのフォーマット文字列。                                                    |
| `version_format`    | `'v${raw}'`                                                                      | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'C++ '`                                                                         | コンパイラの詳細を表示する前に使用される記号です。                                           |
| `detect_extensions` | `['cpp', 'cc', 'cxx', 'c++', 'hpp', 'hh', 'hxx', 'h++', 'tcc']`                  | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `[]`                                                                             | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                                                             | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `commands`          | `[ [ 'c++', '--version' ], [ 'g++', '--version' ], [ 'clang++', '--version' ] ]` | コンパイラを検出する方法                                                        |
| `style`             | `'bold 149'`                                                                     | モジュールのスタイルです。                                                       |
| `disabled`          | `true`                                                                           | Disables the `cpp` module.                                          |

### 変数

| 変数      | 設定例     | 説明                      |
| ------- | ------- | ----------------------- |
| name    | clang++ | コンパイラ名                  |
| version | 13.0.0  | コンパイラのバージョン             |
| symbol  |         | オプション `symbol` の値をミラーする |
| style   |         | オプション `style` の値をミラーする  |

### Commands

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycpp', '--version']`. StarshipはSTDOUTから結果が得られるまで各コマンドを実行を試みます。

If a C++ compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### 設定例

```toml
# ~/.config/starship.toml

[cpp]
disabled = false
format = 'via [$name $version]($style)'
```
