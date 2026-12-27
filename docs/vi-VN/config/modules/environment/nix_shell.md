# Nix-shell

The `nix_shell` module shows the [nix-shell](https://nixos.org/guides/nix-pills/developing-with-nix-shell.html) environment.
The module will be shown when inside a nix-shell environment.

### Các tuỳ chọn

| Tuỳ chọn      | Mặc định                                     | Mô tả                                                                 |
| ------------- | -------------------------------------------- | --------------------------------------------------------------------- |
| `format`      | `'via [$symbol$state( \($name\))]($style) '` | Định dạng cho module.                                                 |
| `symbol`      | `'❄️  '`                                     | A format string representing the symbol of nix-shell.                 |
| `style`       | `'bold blue'`                                | Kiểu cho module.                                                      |
| `impure_msg`  | `'impure'`                                   | A format string shown when the shell is impure.                       |
| `pure_msg`    | `'pure'`                                     | A format string shown when the shell is pure.                         |
| `unknown_msg` | `''`                                         | A format string shown when it is unknown if the shell is pure/impure. |
| `disabled`    | `false`                                      | Disables the `nix_shell` module.                                      |
| `heuristic`   | `false`                                      | Attempts to detect new `nix shell`-style shells with a heuristic.     |

### Các biến

| Biến    | Ví dụ   | Mô tả                            |
| ------- | ------- | -------------------------------- |
| state   | `pure`  | The state of the nix-shell       |
| name    | `lorri` | The name of the nix-shell        |
| level   | `1`     | Giá trị ghi đè tuỳ chọn `symbol` |
| symbol  |         | Giá trị ghi đè của `style`       |
| style\* |         | Giá trị ghi đè của `style`       |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[nix_shell]
disabled = true
impure_msg = '[impure shell](bold red)'
pure_msg = '[pure shell](bold green)'
unknown_msg = '[unknown shell](bold yellow)'
format = 'via [☃️ $state( \($name\))](bold blue) '
```
