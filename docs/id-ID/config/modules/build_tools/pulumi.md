# Pulumi

The `pulumi` module shows the current username, selected [Pulumi Stack](https://www.pulumi.com/docs/intro/concepts/stack/), and version.

> [!TIP]
> By default the Pulumi version is not shown, since it takes an order of magnitude longer to load than most plugins (~70ms).
> If you still want to enable it, [follow the example shown below](#with-pulumi-version).

Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- The current directory contains either `Pulumi.yaml` or `Pulumi.yml`
- A parent directory contains either `Pulumi.yaml` or `Pulumi.yml` unless `search_upwards` is set to `false`

### Opsi

| Opsi             | Bawaan                                       | Deskripsi                                                                |
| ---------------- | -------------------------------------------- | ------------------------------------------------------------------------ |
| `format`         | `'via [$symbol($username@)$stack]($style) '` | The format string for the module.                                        |
| `version_format` | `'v${raw}'`                                  | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`         | `' '`                                       | A format string shown before the Pulumi stack.                           |
| `style`          | `'bold 5'`                                   | Gaya penataan untuk modul.                                               |
| `search_upwards` | `true`                                       | Enable discovery of pulumi config files in parent directories.           |
| `disabled`       | `false`                                      | Disables the `pulumi` module.                                            |

### Variabel

| Variabel | Contoh     | Deskripsi                        |
| -------- | ---------- | -------------------------------- |
| version  | `v0.12.24` | The version of `pulumi`          |
| stack    | `dev`      | The current Pulumi stack         |
| username | `alice`    | The current Pulumi username      |
| symbol   |            | Menyalin nilai dari opsi `style` |
| style\*  |            | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

#### With Pulumi Version {#with-pulumi-version}

```toml
# ~/.config/starship.toml

[pulumi]
format = '[🛥 ($version )$stack]($style) '
```

#### Without Pulumi version

```toml
# ~/.config/starship.toml
[pulumi]
symbol = '🛥 '
format = '[$symbol$stack]($style) '
```
