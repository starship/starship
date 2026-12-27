# Pixi

The `pixi` module shows the installed [pixi](https://pixi.sh) version as well as the activated environment, if `$PIXI_ENVIRONMENT_NAME` is set.

> [!TIP] This does not suppress pixi's own prompt modifier, you may want to run `pixi config set shell.change-ps1 false`.

### Opsi

| Opsi                       | Bawaan                                                  | Deskripsi                                                                         |
| -------------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`                   | `'via [$symbol($version )(\($environment\) )]($style)'` | Format dari modul.                                                                |
| `version_format`           | `'v${raw}'`                                             | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch`.         |
| `symbol`                   | `'🧚 '`                                                 | Simbol yang digunakan sebelum nama environment.                                   |
| `style`                    | `'yellow bold'`                                         | Gaya penataan untuk modul.                                                        |
| `show_default_environment` | `true`                                                  | Whether to indicate that the `default` environment of your project is activated.  |
| `pixi_binary`              | `['pixi']`                                              | Configures the pixi binary that Starship should execute when getting the version. |
| `detect_extensions`        | `[]`                                                    | Ekstensi mana yang sebaiknya memicu modul ini.                                    |
| `detect_files`             | `['pixi.toml', 'pixi.lock']`                            | filenames mana yang sebaiknya memicu modul ini.                                   |
| `detect_folders`           | `[]`                                                    | Folder mana yang sebaiknya memicul modul ini.                                     |
| `disabled`                 | `false`                                                 | Disables the `pixi` module.                                                       |

### Variabel

| Variabel     | Contoh       | Deskripsi                         |
| ------------ | ------------ | --------------------------------- |
| version      | `v0.33.0`    | The version of `pixi`             |
| environment  | `py311`      | The current pixi environment      |
| project_name | `my-project` | Menyalin nilai dari opsi `symbol` |
| symbol       |              | Menyalin nilai dari opsi `style`  |
| style        |              | Menyalin nilai dari opsi `style`  |

### Contoh

```toml
# ~/.config/starship.toml

[pixi]
format = '[$symbol$environment](yellow) '
```
