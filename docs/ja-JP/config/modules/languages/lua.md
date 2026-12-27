# Lua

The `lua` module shows the currently installed version of [Lua](http://www.lua.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `.lua-version` file
- The current directory contains a `lua` directory
- The current directory contains a file with the `.lua` extension

### オプション

| オプション               | デフォルト                                | 説明                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                          | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🌙 '`                              | Luaのシンボルを表すフォーマット文字列                                                |
| `detect_extensions` | `['lua']`                            | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['.lua-version']`                   | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `['lua']`                            | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold blue'`                        | モジュールのスタイルです。                                                       |
| `lua_binary`        | `'lua'`                              | Starshipがバージョンを取得するときに実行するLuaバイナリを設定します。                            |
| `disabled`          | `false`                              | Disables the `lua` module.                                          |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v5.4.0` | The version of `lua`    |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[lua]
format = 'via [🌕 $version](bold blue) '
```
