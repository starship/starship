# Status

The `status` module displays the exit code of the previous command.
If $success_symbol is empty (default), the module will be shown only if the exit code is not `0`.
終了ステータスは符号付き32ビット整数にキャストされます。

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション                       | デフォルト                                                                          | 説明                                                                    |
| --------------------------- | ------------------------------------------------------------------------------ | --------------------------------------------------------------------- |
| `format`                    | `'[$symbol$status]($style) '`                                                  | モジュールのフォーマットです。                                                       |
| `記号`                        | `'❌'`                                                                          | プログラムエラー時に表示される記号です。                                                  |
| `success_symbol`            | `''`                                                                           | プログラム成功時に表示される記号です。                                                   |
| `not_executable_symbol`     | `'🚫'`                                                                         | ファイルが実行可能ファイルでないときに表示されるシンボルです。                                       |
| `not_found_symbol`          | `'🔍'`                                                                         | コマンドが見つからないときに表示されるシンボルです。                                            |
| `sigint_symbol`             | `'🧱'`                                                                         | SIGINT (Ctrl + c) に際して表示されるシンボルです。                                    |
| `signal_symbol`             | `'⚡'`                                                                          | 任意のシグナルに対して表示されるシンボルです。                                               |
| `style`                     | `'bold red'`                                                                   | モジュールのスタイルです。                                                         |
| `success_style`             |                                                                                | The style used on program success (defaults to `style` if unset).     |
| `failure_style`             |                                                                                | The style used on program failure (defaults to `style` if unset).     |
| `recognize_signal_code`     | `true`                                                                         | 終了ステータスからシグナルへのマッピングを有効にします。                                          |
| `map_symbol`                | `false`                                                                        | 終了ステータスからシンボルへのマッピングを有効にします。                                          |
| `pipestatus`                | `false`                                                                        | パイプステータス表示を有効にします。                                                    |
| `pipestatus_separator`      | <code>&vert;</code>                                                            | パイプラインの各要素を分割するのに使う記号を指定します。フォーマット文字列がサポートされます。                       |
| `pipestatus_format`         | `'\[$pipestatus\] => [$symbol$common_meaning$signal_name$maybe_int]($style) '` | コマンドがパイプラインである場合のモジュールのフォーマットです。                                      |
| `pipestatus_segment_format` |                                                                                | When specified, replaces `format` when formatting pipestatus segments |
| `disabled`                  | `true`                                                                         | Disables the `status` module.                                         |

### 変数

| 変数             | 設定例     | 説明                                                                                           |
| -------------- | ------- | -------------------------------------------------------------------------------------------- |
| status         | `127`   | 直前のコマンドの終了ステータス                                                                              |
| hex_status     | `0x7F`  | 直前のコマンドの終了ステータスを16進数で表記したもの                                                                  |
| int            | `127`   | 直前のコマンドの終了ステータス                                                                              |
| common_meaning | `ERROR` | シグナルでない場合、終了ステータスの意味                                                                         |
| signal_number  | `9`     | シグナルで終了した場合、終了ステータスに対応するシグナル番号                                                               |
| signal_name    | `KILL`  | シグナルで終了した場合、終了ステータスに対応するシグナル名                                                                |
| maybe_int      | `7`     | 対応する意味が見つからない場合にのみ、終了コード番号を含みます。                                                             |
| pipestatus     |         | パイプラインプログラムの終了ステータスの表示です。pipestatus_format の中でのみ使用できます。                                      |
| symbol         |         | オプション `symbol` の値をミラーする                                                                      |
| style\*        |         | Mirrors the value of option `success_style` on program success and `failure_style` otherwise |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[status]
style = 'bg:blue'
symbol = '🔴 '
success_symbol = '🟢 SUCCESS'
format = '[\[$symbol$common_meaning$signal_name$maybe_int\]]($style) '
map_symbol = true
disabled = false
```
