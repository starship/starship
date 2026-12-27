# Dart

The `dart` module shows the currently installed version of [Dart](https://dart.dev/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori terkini yang berisikan sebuah file berekstensi `.dart`
- Direktori terkini yang berisikan sebuah direktori `dart_tool`
- Direktori terkini yang berisikan sebuah file `pubspec.yaml`, `pubspec.yml` atau `pubspec.lock`

### Opsi

| Opsi                | Bawaan                                            | Deskripsi                                                                |
| ------------------- | ------------------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`              | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                                       | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🎯 '`                                           | Sebuah format string yang melambangkan simbol Dart                       |
| `detect_extensions` | `['dart']`                                        | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['pubspec.yaml', 'pubspec.yml', 'pubspec.lock']` | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `['.dart_tool']`                                  | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold blue'`                                     | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                           | Menonaktifkan modul `dart`.                                              |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `v2.8.4` | Versi dari `dart`                |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[dart]
format = 'via [🔰 $version](bold red) '
```
