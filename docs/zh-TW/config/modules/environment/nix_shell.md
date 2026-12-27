# Nix-shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
這個模組會在 nix-shell 環境中顯示。

### 選項

| 選項            | 預設                                           | 說明                                                                    |
| ------------- | -------------------------------------------- | --------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | 此模組的格式。                                                               |
| `符號`          | `'❄️  '`                                     | 用來表示 nix-shell 符號的格式化字串。                                              |
| `style`       | `'bold blue'`                                | 這個模組的風格。                                                              |
| `impure_msg`  | `'impure'`                                   | A format string shown when the shell is impure.                       |
| `pure_msg`    | `'pure'`                                     | A format string shown when the shell is pure.                         |
| `unknown_msg` | `''`                                         | A format string shown when it is unknown if the shell is pure/impure. |
| `disabled`    | `false`                                      | Disables the `nix_shell` module.                                      |
| `heuristic`   | `false`                                      | Attempts to detect new `nix shell`-style shells with a heuristic.     |

### 變數

| 變數      | 範例      | 說明                                                                            |
| ------- | ------- | ----------------------------------------------------------------------------- |
| state   | `pure`  | nix-shell 的狀態                                                                 |
| name    | `lorri` | nix-shell 的名稱                                                                 |
| level   | `1`     | The depth level of the nix-shell (Only when using [Lix](https://lix.systems)) |
| symbol  |         | 對應 `symbol` 選項的設定值                                                            |
| style\* |         | 對應 `style` 選項的設定值                                                             |

\*: 此變數僅能用於 style 字串的一部分

### 範例

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
