# Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both HashiCorp Terraform and OpenTofu for version detection.

> [!TIP]
> By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

By default the module will be shown if any of the following conditions are met:

- The current directory contains a `.terraform` folder
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### 選項

| 選項                  | 預設                                                      | 說明                                                                        |
| ------------------- | ------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$workspace]($style) '`                    | 此模組的格式。                                                                   |
| `version_format`    | `'v${raw}'`                                             | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `符號`                | `'💠 '`                                                 | A format string shown before the terraform workspace.                     |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | 應觸發此模組的副檔名。                                                               |
| `detect_files`      | `[]`                                                    | 應觸發此模組的檔案名稱。                                                              |
| `detect_folders`    | `['.terraform']`                                        | 應觸發此模組的資料夾名稱。                                                             |
| `style`             | `'bold 105'`                                            | 這個模組的風格。                                                                  |
| `disabled`          | `false`                                                 | Disables the `terraform` module.                                          |
| `commands`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.                              |

### 變數

| 變數        | 範例         | 說明                              |
| --------- | ---------- | ------------------------------- |
| version   | `v0.12.24` | The version of `terraform`      |
| workspace | `預設`       | The current Terraform workspace |
| symbol    |            | 對應 `symbol` 選項的設定值              |
| style\*   |            | 對應 `style` 選項的設定值               |

\*: 此變數僅能用於 style 字串的一部分

### 範例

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
