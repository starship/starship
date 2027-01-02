# OCaml

The `ocaml` module shows the currently installed version of [OCaml](https://ocaml.org/).
デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a file with `.opam` extension or `_opam` directory
- The current directory contains a `esy.lock` directory
- The current directory contains a `dune` or `dune-project` file
- The current directory contains a `jbuild` or `jbuild-ignore` file
- The current directory contains a `.merlin` file
- The current directory contains a file with `.ml`, `.mli`, `.re` or `.rei` extension

### オプション

| オプション                     | デフォルト                                                                    | 説明                                                                  |
| ------------------------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------- |
| `format`                  | `'via [$symbol($version )(\($switch_indicator$switch_name\) )]($style)'` | モジュールのフォーマット文字列。                                                    |
| `version_format`          | `'v${raw}'`                                                              | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                      | `'🐫 '`                                                                  | The symbol used before displaying the version of OCaml.             |
| `global_switch_indicator` | `''`                                                                     | The format string used to represent global OPAM switch.             |
| `local_switch_indicator`  | `'*'`                                                                    | The format string used to represent local OPAM switch.              |
| `detect_extensions`       | `['opam', 'ml', 'mli', 're', 'rei']`                                     | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`            | `['dune', 'dune-project', 'jbuild', 'jbuild-ignore', '.merlin']`         | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`          | `['_opam', 'esy.lock']`                                                  | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`                   | `'bold yellow'`                                                          | モジュールのスタイルです。                                                       |
| `disabled`                | `false`                                                                  | Disables the `ocaml` module.                                        |

### 変数

| 変数               | 設定例          | 説明                                                                                       |
| ---------------- | ------------ | ---------------------------------------------------------------------------------------- |
| version          | `v4.10.0`    | The version of `ocaml`                                                                   |
| switch_name      | `my-project` | The active OPAM switch                                                                   |
| switch_indicator |              | Mirrors `global_switch_indicator` or `local_switch_indicator` for the active OPAM switch |
| symbol           |              | オプション `symbol` の値をミラーする                                                                  |
| style\*          |              | オプション `style` の値をミラーする                                                                   |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[ocaml]
format = 'via [🐪 $version]($style) '
```
