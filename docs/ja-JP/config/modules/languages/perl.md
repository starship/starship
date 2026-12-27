# Perl

The `perl` module shows the currently installed version of [Perl](https://www.perl.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `Makefile.PL` or `Build.PL` file
- The current directory contains a `cpanfile` or `cpanfile.snapshot` file
- The current directory contains a `META.json` file or `META.yml` file
- The current directory contains a `.perl-version` file
- The current directory contains a `.pl`, `.pm` or `.pod`

### オプション

| オプション               | デフォルト                                                                                                    | 説明                                                                  |
| ------------------- | -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                     | モジュールのフォーマット文字列。                                                    |
| `version_format`    | `'v${raw}'`                                                                                              | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'🐪 '`                                                                                                  | The symbol used before displaying the version of Perl               |
| `detect_extensions` | `['pl', 'pm', 'pod']`                                                                                    | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `['Makefile.PL', 'Build.PL', 'cpanfile', 'cpanfile.snapshot', 'META.json', 'META.yml', '.perl-version']` | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `[]`                                                                                                     | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold 149'`                                                                                             | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                                                                                  | Disables the `perl` module.                                         |

### 変数

| 変数      | 設定例       | 説明                      |
| ------- | --------- | ----------------------- |
| version | `v5.26.1` | The version of `perl`   |
| symbol  |           | オプション `symbol` の値をミラーする |
| style\* |           | オプション `style` の値をミラーする  |

### 設定例

```toml
# ~/.config/starship.toml

[perl]
format = 'via [🦪 $version]($style) '
```
