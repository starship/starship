# Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both Hashicorp Terraform and OpenTofu for version detection.

> [!TIP]
> By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `.terraform` folder
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### Opções

| Opções              | Padrão                                                  | Descrição                                                                 |
| ------------------- | ------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$workspace]($style) '`                    | A string de formato do módulo.                                            |
| `version_format`    | `'v${raw}'`                                             | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'💠 '`                                                 | Uma string que é exibida antes do workspace terraform.                    |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `[]`                                                    | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `['.terraform']`                                        | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold 105'`                                            | O estilo do módulo.                                                       |
| `disabled`          | `false`                                                 | Disables the `terraform` module.                                          |
| `comandos`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.                              |

### Variáveis

| Variável  | Exemplo    | Descrição                         |
| --------- | ---------- | --------------------------------- |
| version   | `v0.12.24` | The version of `terraform`        |
| workspace | `padrão`   | O workspace atual do Terraform    |
| symbol    |            | Espelha o valor da opção `symbol` |
| style\*   |            | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

#### With Terraform Version {#with-terraform-version}

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$version $workspace]($style) '
```

#### Sem a versão do Terraform

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$workspace]($style) '
```
