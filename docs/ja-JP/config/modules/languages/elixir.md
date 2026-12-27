# Elixir

The `elixir` module shows the currently installed version of [Elixir](https://elixir-lang.org/) and [Erlang/OTP](https://erlang.org/doc/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `mix.exs` file.

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module elixirのフォーマットです。                                             |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'💧 '`                              | Elixir/Erlangのバージョンを表示する前に使用される記号です。                                |
| `detect_extensions` | `[]`                                 | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['mix.exs']`                        | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold purple'`                      | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                              | Disables the `elixir` module.                                       |

### 変数

| 変数          | 設定例     | 説明                          |
| ----------- | ------- | --------------------------- |
| version     | `v1.10` | The version of `elixir`     |
| otp_version |         | The otp version of `elixir` |
| symbol      |         | オプション `symbol` の値をミラーする     |
| style\*     |         | オプション `style` の値をミラーする      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[elixir]
symbol = '🔮 '
```
