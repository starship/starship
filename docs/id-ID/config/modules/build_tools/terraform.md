# Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both Hashicorp Terraform and OpenTofu for version detection.

> [!TIP]
> By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

Secara bawaan, modul akan aktif jika beberapa syarat berikut telah terpenuhi:

- The current directory contains a `.terraform` folder
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### Opsi

| Opsi                | Bawaan                                                  | Deskripsi                                                                |
| ------------------- | ------------------------------------------------------- | ------------------------------------------------------------------------ |
| `format`            | `'via [$symbol$workspace]($style) '`                    | The format string for the module.                                        |
| `version_format`    | `'v${raw}'`                                             | Format dari versi. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'💠 '`                                                 | A format string shown before the terraform workspace.                    |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | Ekstensi mana yang sebaiknya memicu modul ini.                           |
| `detect_files`      | `[]`                                                    | filenames mana yang sebaiknya memicu modul ini.                          |
| `detect_folders`    | `['.terraform']`                                        | Folder mana yang sebaiknya memicul modul ini.                            |
| `style`             | `'bold 105'`                                            | Gaya penataan untuk modul.                                               |
| `disabled`          | `false`                                                 | Disables the `terraform` module.                                         |
| `commands`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.                             |

### Variabel

| Variabel  | Contoh     | Deskripsi                        |
| --------- | ---------- | -------------------------------- |
| version   | `v0.12.24` | The version of `terraform`       |
| workspace | `bawaan`   | The current Terraform workspace  |
| symbol    |            | Menyalin nilai dari opsi `style` |
| style\*   |            | Menyalin nilai dari opsi `style` |

\*: Variabel tersebut hanya dapat digunakan sebagai bagian dari penataan string

### Contoh

#### With Terraform Version {#with-terraform-version}

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$version $workspace]($style) '
```

#### Without Terraform version

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$workspace]($style) '
```
