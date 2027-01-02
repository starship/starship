# Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both HashiCorp Terraform and OpenTofu for version detection.

> [!TIP]
> By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `.terraform` folder
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### Opciones

| Opción              | Predeterminado                                          | Descripción                                                                  |
| ------------------- | ------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$workspace]($style) '`                    | La cadena de formato para el módulo.                                         |
| `version_format`    | `'v${raw}'`                                             | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'💠 '`                                                 | Una cadena de formato que se muestra antes del espacio de trabajo terraform. |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `[]`                                                    | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `['.terraform']`                                        | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold 105'`                                            | El estilo del módulo.                                                        |
| `disabled`          | `false`                                                 | Disables the `terraform` module.                                             |
| `commands`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.                                 |

### Variables

| Variable        | Ejemplo          | Descripción                               |
| --------------- | ---------------- | ----------------------------------------- |
| version         | `v0.12.24`       | The version of `terraform`                |
| área de trabajo | `predeterminado` | El espacio de trabajo actual de Terraform |
| symbol          |                  | Refleja el valor de la opción `symbol`    |
| style\*         |                  | Refleja el valor de la opción `style`     |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

#### With Terraform Version {#with-terraform-version}

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$version $workspace]($style) '
```

#### Sin Terraform Version

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$workspace]($style) '
```
