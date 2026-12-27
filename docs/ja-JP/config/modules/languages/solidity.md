# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/)
The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### オプション

| オプション               | デフォルト                               | 説明                                                                  |
| ------------------- | ----------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'S '`                              | A format string representing the symbol of Solidity                 |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                  |
| `detect_extensions` | `['sol']`                           | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `[]`                                | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold blue'`                       | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                             | Disables this module.                                               |

### 変数

| 変数      | 設定例      | 説明                        |
| ------- | -------- | ------------------------- |
| version | `v0.8.1` | The version of `solidity` |
| symbol  |          | オプション `symbol` の値をミラーする   |
| style\* |          | オプション `style` の値をミラーする    |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
