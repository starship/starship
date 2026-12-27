# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### オプション

| オプション               | デフォルト                                  | 説明                                                                                                     |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `truncation_length` | `1`                                    | 環境パスを切り捨てて表示するディレクトリの数。 `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `記号`                | `'🅢 '`                                | 環境名の直前に使用されるシンボルです。                                                                                    |
| `style`             | `'bold blue'`                          | モジュールのスタイルです。                                                                                          |
| `format`            | `'via [$symbol$environment]($style) '` | module のフォーマットです。                                                                                      |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                           |

### 変数

| 変数          | 設定例          | 説明                      |
| ----------- | ------------ | ----------------------- |
| environment | `astronauts` | 現在の spack 環境            |
| symbol      |              | オプション `symbol` の値をミラーする |
| style\*     |              | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
