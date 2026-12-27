# Buf

The `buf` module shows the currently installed version of [Buf](https://buf.build). By default, the module is shown if the current directory contains a [`buf.yaml`](https://docs.buf.build/configuration/v1/buf-yaml), [`buf.gen.yaml`](https://docs.buf.build/configuration/v1/buf-gen-yaml), or [`buf.work.yaml`](https://docs.buf.build/configuration/v1/buf-work-yaml) configuration file.

### オプション

| オプション               | デフォルト                                           | 説明                               |
| ------------------- | ----------------------------------------------- | -------------------------------- |
| `format`            | `'with [$symbol($version )]($style)'`           | The format for the `buf` module. |
| `version_format`    | `'v${raw}'`                                     | バージョンのフォーマット。                    |
| `記号`                | `'🐃 '`                                         | Bufのバージョンを表示する前に使用される記号です。       |
| `detect_extensions` | `[]`                                            | どの拡張子がこのモジュールをアクティブにするか          |
| `detect_files`      | `['buf.yaml', 'buf.gen.yaml', 'buf.work.yaml']` | どのファイル名がこのモジュールをアクティブにするか        |
| `detect_folders`    | `[]`                                            | どのフォルダーがこのモジュールをアクティブにするか        |
| `style`             | `'bold blue'`                                   | モジュールのスタイルです。                    |
| `disabled`          | `false`                                         | Disables the `elixir` module.    |

### 変数

| 変数        | 設定例      | 説明                      |
| --------- | -------- | ----------------------- |
| `version` | `v1.0.0` | The version of `buf`    |
| `記号`      |          | オプション `symbol` の値をミラーする |
| `style`\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[buf]
symbol = '🦬 '
```
