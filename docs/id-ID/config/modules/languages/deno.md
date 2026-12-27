# Deno

The `deno` module shows you your currently installed version of [Deno](https://deno.land/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- The current directory contains a `deno.json`, `deno.jsonc`, `deno.lock`, `mod.ts`, `mod.js`, `deps.ts` or `deps.js` file

### Opsi

| Opsi                | Bawaan                                                                               | Deskripsi                                                                |
| ------------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`                                                 | Format dari modul.                                                       |
| `version_format`    | `'v${raw}'`                                                                          | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'🦕 '`                                                                              | Sebuah format string yang melambangkan simbol Deno                       |
| `detect_extensions` | `[]`                                                                                 | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `['deno.json', 'deno.jsonc', 'deno.lock', 'mod.ts', 'mod.js', 'deps.ts', 'deps.js']` | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `[]`                                                                                 | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'green bold'`                                                                       | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                                                              | Menonaktifkan modul `deno`.                                              |

### Variabel

| Variabel | Contoh   | Deskripsi                        |
| -------- | -------- | -------------------------------- |
| version  | `v1.8.3` | Versi dari `deno`                |
| symbol   |          | Menyalin nilai dari opsi `style` |
| style\*  |          | Menyalin nilai dari opsi `style` |

### Contoh

```toml
# ~/.config/starship.toml

[deno]
format = 'via [🦕 $version](green bold) '
```
