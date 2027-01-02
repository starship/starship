# Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `stack.yaml` file
- The current directory contains a `cabal.project` file
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### オプション

| オプション               | デフォルト                                | 説明                             |
| ------------------- | ------------------------------------ | ------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | module のフォーマットです。              |
| `記号`                | `'λ '`                               | Haskell の記号を表すフォーマット文字列です。     |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | どの拡張子がこのモジュールをアクティブにするか        |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | どのファイル名がこのモジュールをアクティブにするか      |
| `detect_folders`    | `[]`                                 | どのフォルダーがこのモジュールをアクティブにするか      |
| `style`             | `'bold purple'`                      | モジュールのスタイルです。                  |
| `disabled`          | `false`                              | Disables the `haskell` module. |

### 変数

| 変数           | 設定例         | 説明                                                                                      |
| ------------ | ----------- | --------------------------------------------------------------------------------------- |
| version      |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot     | `lts-18.12` | 現在選択されている Stack スナップショットです。                                                             |
| ghc\_version | `9.2.1`     | 現在インストールされている GHC バージョンです。                                                              |
| symbol       |             | オプション `symbol` の値をミラーする                                                                 |
| style\*      |             | オプション `style` の値をミラーする                                                                  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。
