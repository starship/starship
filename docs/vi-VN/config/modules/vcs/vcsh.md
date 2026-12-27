# VCSH

The `vcsh` module displays the current active [VCSH](https://github.com/RichiH/vcsh) repository.
The module will be shown only if a repository is currently in use.

### Các tuỳ chọn

| Tuỳ chọn   | Mặc định                         | Mô tả                                                  |
| ---------- | -------------------------------- | ------------------------------------------------------ |
| `symbol`   | `''`                             | The symbol used before displaying the repository name. |
| `style`    | `'bold yellow'`                  | Kiểu cho module.                                       |
| `format`   | `'vcsh [$symbol$repo]($style) '` | Định dạng cho module.                                  |
| `disabled` | `false`                          | Disables the `vcsh` module.                            |

### Các biến

| Biến    | Ví dụ                                       | Mô tả                      |
| ------- | ------------------------------------------- | -------------------------- |
| repo    | `dotfiles` if in a VCSH repo named dotfiles | The active repository name |
| symbol  |                                             | Giá trị ghi đè của `style` |
| style\* | `black bold dimmed`                         | Giá trị ghi đè của `style` |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

```toml
# ~/.config/starship.toml

[vcsh]
format = '[🆅 $repo](bold blue) '
```
