# Elixir

The `elixir` module shows the currently installed version of [Elixir](https://elixir-lang.org/) and [Erlang/OTP](https://erlang.org/doc/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori terkini yang berisikan sebuah file `mix.exs`.

### Opsi

| Opsi                | Bawaan                               | Deskripsi                                                                |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format dari modul elixir.                                                |
| `version_format`    | `'v${raw}'`                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'💧 '`                              | Simbol yang digunakan sebelum menampilkan versi Elixir/Erlang terkini.   |
| `detect_extensions` | `[]`                                 | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['mix.exs']`                        | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                 | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold purple'`                      | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                              | Menonaktifkan modul `elixir`.                                            |

### Variabel

| Variabel    | Contoh  | Deskripsi                        |
| ----------- | ------- | -------------------------------- |
| version     | `v1.10` | Versi dari `elixir`              |
| otp_version |         | Versi otp dari `elixir`          |
| symbol      |         | Menyalin nilai dari opsi `style` |
| style\*     |         | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[elixir]
symbol = '🔮 '
```
