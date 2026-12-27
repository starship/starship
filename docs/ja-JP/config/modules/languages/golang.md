# Go

The `golang` module shows the currently installed version of [Go](https://golang.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `go.mod` file
- The current directory contains a `go.sum` file
- The current directory contains a `go.work` file
- The current directory contains a `glide.yaml` file
- The current directory contains a `Gopkg.yml` file
- The current directory contains a `Gopkg.lock` file
- The current directory contains a `.go-version` file
- The current directory contains a `Godeps` directory
- The current directory contains a file with the `.go` extension

### オプション

| オプション               | デフォルト                                                                                     | 説明                                                                  |
| ------------------- | ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                      | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                                                                               | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🐹 '`                                                                                   | Go のシンボルを表すフォーマット文字列                                                |
| `detect_extensions` | `['go']`                                                                                  | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['go.mod', 'go.sum', 'go.work', 'glide.yaml', 'Gopkg.yml', 'Gopkg.lock', '.go-version']` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `['Godeps']`                                                                              | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold cyan'`                                                                             | モジュールのスタイルです。                                                       |
| `not_capable_style` | `'bold red'`                                                                              | go.mod ファイル中の go ディレクティブがインストールされている Go のバージョンと一致しないときのモジュールのスタイル。  |
| `disabled`          | `false`                                                                                   | Disables the `golang` module.                                       |

### 変数

| 変数          | 設定例       | 説明                                                                                                                                          |
| ----------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| version     | `v1.12.1` | The version of `go`                                                                                                                         |
| mod_version | `1.16`    | `go` version requirement as set in the go directive of `go.mod`. Will only show if the version requirement does not match the `go` version. |
| symbol      |           | オプション `symbol` の値をミラーする                                                                                                                     |
| style\*     |           | オプション `style` の値をミラーする                                                                                                                      |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[golang]
format = 'via [🏎💨 $version](bold cyan) '
```

### Using `mod_version`

```toml
# ~/.config/starship.toml

[golang]
format = 'via [$symbol($version )($mod_version )]($style)'
```
