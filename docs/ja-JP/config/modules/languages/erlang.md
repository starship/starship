# Erlang

The `erlang` module shows the currently installed version of [Erlang/OTP](https://erlang.org/doc/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `rebar.config` file.
- The current directory contains a `erlang.mk` file.

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `' '`                               | Erlangのバージョンを表示する前に使用される記号です。                                       |
| `style`             | `'bold red'`                         | モジュールのスタイルです。                                                       |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['rebar.config', 'erlang.mk']`      | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `disabled`          | `false`                              | Disables the `erlang` module.                                       |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v22.1.3` | The version of `erlang` |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[erlang]
format = 'via [e $version](bold red) '
```
