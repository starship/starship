# Raku

The `raku` module shows the currently installed version of [Raku](https://www.raku.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `META6.json` file
- The current directory contains a `.p6`, `.pm6`, `.raku`, `.rakumod` or `.pod6`

### オプション

| オプション               | デフォルト                                            | 説明                                                                  |
| ------------------- | ------------------------------------------------ | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version-$vm_version )]($style)'` | モジュールのフォーマット文字列。                                                    |
| `version_format`    | `'${raw}'`                                       | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🦋 '`                                          | The symbol used before displaying the version of Raku               |
| `detect_extensions` | `['p6', 'pm6', 'pod6', 'raku', 'rakumod']`       | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['META6.json']`                                 | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                             | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold 149'`                                     | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                          | Disables the `raku` module.                                         |

### 変数

| 変数         | 設定例    | 説明                                   |
| ---------- | ------ | ------------------------------------ |
| version    | `v6.d` | The version of `raku`                |
| vm_version | `moar` | The version of VM `raku` is built on |
| symbol     |        | オプション `symbol` の値をミラーする              |
| style\*    |        | オプション `style` の値をミラーする               |

### 設定例

```toml
# ~/.config/starship.toml

[raku]
format = 'via [🦪 $version]($style) '
```
