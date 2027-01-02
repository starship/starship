# Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both HashiCorp Terraform and OpenTofu for version detection.

> [!TIP] By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

By default the module will be shown if any of the following conditions are met:

- The current directory contains a `.terraform` folder
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### Opzioni

| Opzione             | Default                                                 | Descrizione                                                                       |
| ------------------- | ------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$workspace]($style) '`                    | The format string for the module.                                                 |
| `version_format`    | `'v${raw}'`                                             | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `symbol`            | `'💠 '`                                                 | A format string shown before the terraform workspace.                             |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `[]`                                                    | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `['.terraform']`                                        | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `style`             | `'bold 105'`                                            | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                                                 | Disables the `terraform` module.                                                  |
| `commands`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.                                      |

### Variables

| Variable  | Esempio    | Descrizione                          |
| --------- | ---------- | ------------------------------------ |
| version   | `v0.12.24` | The version of `terraform`           |
| workspace | `default`  | The current Terraform workspace      |
| symbol    |            | Mirrors the value of option `symbol` |
| style\*   |            | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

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
