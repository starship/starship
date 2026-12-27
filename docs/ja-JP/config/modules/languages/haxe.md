# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### オプション

| オプション               | デフォルト                                          | 説明                                                                  |
| ------------------- | ---------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`           | module のフォーマットです。                                                   |
| `version_format`    | `'v${raw}'`                                    | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `記号`                | `'⌘ '`                                         | A format string representing the symbol of Haxe.                    |
| `style`             | `'bold fg:202'`                                | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                         |

### 変数

| 変数      | 設定例      | 説明                      |
| ------- | -------- | ----------------------- |
| version | `v4.2.5` | The version of `haxe`   |
| symbol  |          | オプション `symbol` の値をミラーする |
| style\* |          | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
