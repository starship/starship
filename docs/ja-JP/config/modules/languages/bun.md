# Bun

The `bun` module shows the currently installed version of the [bun](https://bun.sh) JavaScript runtime.
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `bun.lock` file
- The current directory contains a `bun.lockb` file
- The current directory contains a `bunfig.toml` file

### オプション

| オプション               | デフォルト                                      | 説明                                                                  |
| ------------------- | ------------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`       | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                                | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🥟 '`                                    | Bun のシンボルを表すフォーマット文字列                                               |
| `detect_extensions` | `[]`                                       | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                       | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold red'`                               | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                    | Disables the `bun` module.                                          |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v0.1.4` | The version of `bun`    |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### フォーマットの変更

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```
