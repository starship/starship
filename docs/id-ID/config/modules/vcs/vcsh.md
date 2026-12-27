# VCSH

The `vcsh` module displays the current active [VCSH](https://github.com/RichiH/vcsh) repository.
The module will be shown only if a repository is currently in use.

### Opsi

| Opsi       | Bawaan                           | Deskripsi                                              |
| ---------- | -------------------------------- | ------------------------------------------------------ |
| `symbol`   | `''`                             | The symbol used before displaying the repository name. |
| `style`    | `'bold yellow'`                  | Gaya penataan untuk modul.                             |
| `format`   | `'vcsh [$symbol$repo]($style) '` | Format dari modul.                                     |
| `disabled` | `false`                          | Disables the `vcsh` module.                            |

### Variabel

| Variabel | Contoh                                      | Deskripsi                        |
| -------- | ------------------------------------------- | -------------------------------- |
| repo     | `dotfiles` if in a VCSH repo named dotfiles | The active repository name       |
| symbol   |                                             | Menyalin nilai dari opsi `style` |
| style\*  | `black bold dimmed`                         | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[vcsh]
format = '[🆅 $repo](bold blue) '
```
