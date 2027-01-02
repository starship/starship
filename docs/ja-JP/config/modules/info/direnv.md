# Direnv

The `direnv` module shows the status of the current rc file if one is present. The status includes the path to the rc file, whether it is loaded, and whether it has been allowed by `direnv`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### オプション

| オプション               | デフォルト                                  | 説明                                                      |
| ------------------- | -------------------------------------- | ------------------------------------------------------- |
| `format`            | `'[$symbol$loaded/$allowed]($style) '` | module のフォーマットです。                                       |
| `記号`                | `'direnv '`                            | Direnv コンテキストの前に表示される記号です。                              |
| `style`             | `'bold bright-yellow'`                 | モジュールのスタイルです。                                           |
| `disabled`          | `true`                                 | Disables the `direnv` module.                           |
| `detect_extensions` | `[]`                                   | どの拡張子がこのモジュールをアクティブにするか                                 |
| `detect_files`      | `['.envrc']`                           | どのファイル名がこのモジュールをアクティブにするか                               |
| `detect_folders`    | `[]`                                   | どのフォルダーがこのモジュールをアクティブにするか                               |
| `detect_env_vars`   | `['DIRENV_FILE']`                      | Which environment variables should trigger this module. |
| `allowed_msg`       | `'allowed'`                            | Rcファイルが許可されているとき (allowed) に表示されるメッセージです。               |
| `not_allowed_msg`   | `'not allowed'`                        | The message displayed when an rc file is not allowed.   |
| `denied_msg`        | `'denied'`                             | Rcファイルが拒否されているとき (denied) に表示されるメッセージです。                |
| `loaded_msg`        | `'loaded'`                             | Rcファイルがロードされているときに表示されるメッセージです。                         |
| `unloaded_msg`      | `'not loaded'`                         | Rcファイルがロードされていないときに表示されるメッセージです。                        |

### 変数

| 変数      | 設定例                 | 説明                                    |
| ------- | ------------------- | ------------------------------------- |
| loaded  | `loaded`            | 現在のrcファイルがロードされているかどうか。               |
| allowed | `denied`            | 現在のrcファイルが許可されているかどうか。                |
| rc_path | `/home/test/.envrc` | 現在の rc ファイルパス。                        |
| symbol  |                     | Mirrors the value of option `symbol`. |
| style\* | `red bold`          | Mirrors the value of option `style`.  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[direnv]
disabled = false
```
