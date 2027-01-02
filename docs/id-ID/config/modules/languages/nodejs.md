# Node.js

The `nodejs` module shows the currently installed version of [Node.js](https://nodejs.org/).
Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- Direktori ini memiliki berkas `package.json`
- The current directory contains a `.node-version` file
- The current directory contains a `.nvmrc` file
- The current directory contains a `node_modules` directory
- The current directory contains a file with the `.js`, `.mjs` or `.cjs` extension
- The current directory contains a file with the `.ts`, `.mts` or `.cts` extension

Additionally, the module will be hidden by default if the directory contains a `bunfig.toml`, `bun.lock`, or `bun.lockb` file, overriding the above conditions.

### Opsi

| Opsi                | Bawaan                                                                                                                              | Deskripsi                                                                                             |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                                                | Format dari modul.                                                                                    |
| `version_format`    | `'v${raw}'`                                                                                                                         | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch`                              |
| `symbol`            | `' '`                                                                                                                              | A format string representing the symbol of Node.js.                                                   |
| `detect_extensions` | `['js', 'mjs', 'cjs', 'ts', 'mts', 'cts']`                                                                                          | Ekstensi mana yang sebaiknya memicu modul ini.                                                        |
| `detect_files`      | `['package.json', '.node-version', '.nvmrc', '!bunfig.toml', '!bun.lock', '!bun.lockb', '!deno.json', '!deno.jsonc', '!deno.lock']` | filenames mana yang sebaiknya memicu modul ini.                                                       |
| `detect_folders`    | `['node_modules']`                                                                                                                  | Folder mana yang sebaiknya memicul modul ini.                                                         |
| `style`             | `'bold green'`                                                                                                                      | Gaya penataan untuk modul.                                                                            |
| `disabled`          | `false`                                                                                                                             | Disables the `nodejs` module.                                                                         |
| `not_capable_style` | `'bold red'`                                                                                                                        | The style for the module when an engines property in package.json does not match the Node.js version. |

### Variabel

| Variabel        | Contoh     | Deskripsi                                                                                                                                                 |
| --------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| version         | `v13.12.0` | The version of `node`                                                                                                                                     |
| engines_version | `>=12.0.0` | `node` version requirement as set in the engines property of `package.json`. Will only show if the version requirement does not match the `node` version. |
| symbol          |            | Menyalin nilai dari opsi `style`                                                                                                                          |
| style\*         |            | Mirrors the value of option `style`, or `not_capable_style` if `engines.node` rejects the installed version                                               |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

```toml
# ~/.config/starship.toml

[nodejs]
format = 'via [🤖 $version](bold green) '
```
