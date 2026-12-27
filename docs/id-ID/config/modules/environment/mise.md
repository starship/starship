# Mise

The `mise` module shows the current mise health as reported by running `mise doctor`.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opsi

| Opsi                | Bawaan                                                               | Deskripsi                                        |
| ------------------- | -------------------------------------------------------------------- | ------------------------------------------------ |
| `symbol`            | `'mise '`                                                            | The symbol used before displaying _mise_ health. |
| `style`             | `'bold purple'`                                                      | Gaya penataan untuk modul.                       |
| `format`            | `'on [$symbol$health]($style) '`                                     | Format dari modul.                               |
| `detect_extensions` | `[]`                                                                 | Ekstensi mana yang sebaiknya memicu modul ini.   |
| `detect_files`      | `['mise.toml', 'mise.local.toml', '.mise.toml', '.mise.local.toml']` | filenames mana yang sebaiknya memicu modul ini.  |
| `detect_folders`    | `['.mise']`                                                          | Folder mana yang sebaiknya memicul modul ini.    |
| `healthy_symbol`    | `healthy`                                                            | The message displayed when _mise_ is healthy.    |
| `unhealthy_symbol`  | `unhealthy`                                                          | The message displayed when _mise_ is unhealthy.  |
| `disabled`          | `true`                                                               | Disables the `mise` module.                      |

### Variabel

| Variabel | Contoh    | Deskripsi                        |
| -------- | --------- | -------------------------------- |
| health   | `healthy` | The health of _mise_             |
| symbol   |           | Menyalin nilai dari opsi `style` |
| style\*  |           | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[mise]
disabled = false
healthy_symbol = 'ready'
```
