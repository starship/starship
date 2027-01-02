# Baterai

The `battery` module shows how charged the device's battery is and its current charging status.
By default, the module is visible when the device's battery is at or below 10%; configure `display` to change the threshold.

### Opsi

| Opsi                 | Bawaan                            | Deskripsi                                                 |
| -------------------- | --------------------------------- | --------------------------------------------------------- |
| `full_symbol`        | `'󰁹 '`                           | Simbol dimunculkan ketika baterai penuh.                  |
| `charging_symbol`    | `'󰂄 '`                           | Simbol dimunculkan ketika baterai mengisi.                |
| `discharging_symbol` | `'󰂃 '`                           | Simbol dimunculkan ketika baterai terpakai.               |
| `unknown_symbol`     | `'󰂑 '`                           | Simbol dimunculkan ketika keadaan baterai tidak dikenali. |
| `empty_symbol`       | `'󰂎 '`                           | Simbol dimunculkan ketika keadaan baterai kosong.         |
| `paused_symbol`      | `'󱞜 '`                           | The symbol shown when charging is paused.                 |
| `format`             | `'[$symbol$percentage]($style) '` | Format dari modul.                                        |
| `display`            | [link](#battery-display)          | Menampilkan ambang dan gaya dari modul.                   |
| `disabled`           | `false`                           | Menonaktifkan modul `baterai`.                            |

### Contoh

```toml
# ~/.config/starship.toml

[battery]
full_symbol = '🔋 '
charging_symbol = '⚡️ '
discharging_symbol = '💀 '
```

### Battery Display {#battery-display}

The `display` configuration option is used to define when the battery indicator should be shown (threshold), which symbol would be used (symbol), and what it would like (style).
If no `display` is provided. Aturannya seperti yang ditunjukkan:

```toml
[[battery.display]]
threshold = 10
style = 'bold red'
```

Nilai bawaan untuk opsi `charging_symbol` dan `discharging_symbol` adalah nilai dari masing-masing opsi `charging_symbol` dan `discharging_symbol` dari nilai `battery`.

#### Opsi

Opsi dari `display` merupakan sebuah array dari tabel berikut.

| Opsi                 | Bawaan       | Deskripsi                                                                                                            |
| -------------------- | ------------ | -------------------------------------------------------------------------------------------------------------------- |
| `threshold`          | `10`         | The upper bound for the display option.                                                                              |
| `style`              | `'red bold'` | The style used if the display option is in use.                                                                      |
| `charging_symbol`    |              | Simbol opsional ditampilan jika opsi tampilan sedang digunakan, bawaan untuk opsi `charging_symbol` dari baterai.    |
| `discharging_symbol` |              | Simbol opsional ditampilan jika opsi tampilan sedang digunakan, bawaan untuk opsi `discharging_symbol` dari baterai. |

#### Contoh

```toml
[[battery.display]] # 'bold red' style and discharging_symbol when capacity is between 0% and 10%
threshold = 10
style = 'bold red'

[[battery.display]] # 'bold yellow' style and 💦 symbol when capacity is between 10% and 30%
threshold = 30
style = 'bold yellow'
discharging_symbol = '💦 '

# when capacity is over 30%, the battery indicator will not be displayed
```
