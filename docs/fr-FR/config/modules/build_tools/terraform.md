# Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both HashiCorp Terraform and OpenTofu for version detection.

> [!TIP]
> By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `.terraform` folder
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### Options

| Option              | Défaut                                                  | Description                                                                    |
| ------------------- | ------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol$workspace]($style) '`                    | La chaîne de format pour le module.                                            |
| `version_format`    | `'v${raw}'`                                             | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'💠 '`                                                 | Une chaîne de format montrée avant l'espace de travail terraform.              |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `[]`                                                    | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `['.terraform']`                                        | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold 105'`                                            | Le style pour le module.                                                       |
| `disabled`          | `false`                                                 | Disables the `terraform` module.                                               |
| `commandes`         | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.                                   |

### Variables

| Variable  | Exemple    | Description                            |
| --------- | ---------- | -------------------------------------- |
| version   | `v0.12.24` | The version of `terraform`             |
| workspace | `défaut`   | L’espace de travail Terraform courant  |
| symbole   |            | Reflète la valeur de l'option `symbol` |
| style\*   |            | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

#### With Terraform Version {#with-terraform-version}

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$version $workspace]($style) '
```

#### Sans la version de Terraform

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$workspace]($style) '
```
