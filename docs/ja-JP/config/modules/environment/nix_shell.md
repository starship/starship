# Nix-shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
このモジュールは、nixシェル環境内にあるときに表示されます。

### オプション

| オプション         | デフォルト                                        | 説明                                                                    |
| ------------- | -------------------------------------------- | --------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | module のフォーマットです。                                                     |
| `記号`          | `'❄️  '`                                     | A format string representing the symbol of nix-shell.                 |
| `style`       | `'bold blue'`                                | モジュールのスタイルです。                                                         |
| `impure_msg`  | `'impure'`                                   | A format string shown when the shell is impure.                       |
| `pure_msg`    | `'pure'`                                     | A format string shown when the shell is pure.                         |
| `unknown_msg` | `''`                                         | A format string shown when it is unknown if the shell is pure/impure. |
| `disabled`    | `false`                                      | Disables the `nix_shell` module.                                      |
| `heuristic`   | `false`                                      | Attempts to detect new `nix shell`-style shells with a heuristic.     |

### 変数

| 変数      | 設定例     | 説明                                                                            |
| ------- | ------- | ----------------------------------------------------------------------------- |
| state   | `pure`  | The state of the nix-shell                                                    |
| name    | `lorri` | The name of the nix-shell                                                     |
| level   | `1`     | The depth level of the nix-shell (Only when using [Lix](https://lix.systems)) |
| symbol  |         | オプション `symbol` の値をミラーする                                                       |
| style\* |         | オプション `style` の値をミラーする                                                        |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
