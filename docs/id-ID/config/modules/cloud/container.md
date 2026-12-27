# Container

The `container` module displays a symbol and container name, if inside a container.

### Opsi

| Opsi       | Bawaan                           | Deskripsi                                 |
| ---------- | -------------------------------- | ----------------------------------------- |
| `symbol`   | `'⬢'`                            | The symbol shown, when inside a container |
| `style`    | `'bold red dimmed'`              | Gaya penataan untuk modul.                |
| `format`   | `'[$symbol \[$name\]]($style) '` | Format dari modul.                        |
| `disabled` | `false`                          | Disables the `container` module.          |

### Variabel

| Variabel | Contoh              | Deskripsi                        |
| -------- | ------------------- | -------------------------------- |
| name     | `fedora-toolbox:35` | The name of the container        |
| symbol   |                     | Menyalin nilai dari opsi `style` |
| style\*  |                     | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[container]
format = '[$symbol \[$name\]]($style) '
```
