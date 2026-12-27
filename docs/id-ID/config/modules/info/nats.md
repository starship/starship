# NATS

The `nats` module shows the name of the current [NATS](https://nats.io) context.

### Opsi

| Opsi       | Bawaan                        | Deskripsi                                                    |
| ---------- | ----------------------------- | ------------------------------------------------------------ |
| `symbol`   | `'✉️ '`                       | The symbol used before the NATS context (defaults to empty). |
| `style`    | `'bold purple'`               | Gaya penataan untuk modul.                                   |
| `format`   | `'[$symbol($name )]($style)'` | Format dari modul.                                           |
| `disabled` | `true`                        | Disables the `nats` module.                                  |

### Variabel

| Variabel | Contoh      | Deskripsi                        |
| -------- | ----------- | -------------------------------- |
| name     | `localhost` | The name of the NATS context     |
| symbol   |             | Menyalin nilai dari opsi `style` |
| style\*  |             | Menyalin nilai dari opsi `style` |

### Contoh

```toml
[nats]
format = '[$symbol]($style)'
style = 'bold purple'
```
