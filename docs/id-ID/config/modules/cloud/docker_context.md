# Docker Context

The `docker_context` module shows the currently active
[Docker context](https://docs.docker.com/engine/context/working-with-contexts/)
if it's not set to `default` or `desktop-linux`, and does not start with `unix://`.
The `DOCKER_MACHINE_NAME`, `DOCKER_HOST` or `DOCKER_CONTEXT` environment variables
override the context in use. By default, `only_with_files` is `true`, so the module
is also only shown when the current directory contains a matching file.

### Opsi

| Opsi                | Bawaan                                                                                       | Deskripsi                                                                                 |
| ------------------- | -------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$context]($style) '`                                                           | Format dari modul.                                                                        |
| `symbol`            | `'🐳 '`                                                                                      | Simbol yang digunakan sebelum menampilkan Docker context.                                 |
| `only_with_files`   | `true`                                                                                       | Hanya ditampilkan jika terdapat kecocokan                                                 |
| `detect_extensions` | `[]`                                                                                         | Extensions mana yang harusnya memicu modul (butuh `only_with_files` untuk diset true).    |
| `detect_files`      | `['compose.yml', 'compose.yaml', 'docker-compose.yml', 'docker-compose.yaml', 'Dockerfile']` | filenames mana yang harusnya memicu modul ini (butuh `only_with_files` untuk diset true). |
| `detect_folders`    | `[]`                                                                                         | Folder mana yang harusnya memicu modul (butuh `only_with_files` untuk diset true).        |
| `style`             | `'blue bold'`                                                                                | Gaya penataan untuk modul.                                                                |
| `disabled`          | `false`                                                                                      | Menonaktifkan module `docket_context`.                                                    |

### Variabel

| Variabel | Contoh         | Deskripsi                        |
| -------- | -------------- | -------------------------------- |
| context  | `test_context` | Docker context terkini           |
| symbol   |                | Menyalin nilai dari opsi `style` |
| style\*  |                | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[docker_context]
format = 'via [🐋 $context](blue bold)'
```
