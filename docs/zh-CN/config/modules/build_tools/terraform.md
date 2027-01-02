# Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both HashiCorp Terraform and OpenTofu for version detection.

> [!TIP] By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

默认情况下，此组件将在满足以下任意条件时显示：

- 较少转义
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### 配置项

| 选项                  | 默认值                                                     | 描述                                                         |
| ------------------- | ------------------------------------------------------- | ---------------------------------------------------------- |
| `format`            | `'via [$symbol$workspace]($style) '`                    | The format string for the module.                          |
| `version_format`    | `'v${raw}'`                                             | 版本格式 Available vars are `raw`, `major`, `minor`, & `patch` |
| `符号`                | `'💠 '`                                                 | A format string shown before the terraform workspace.      |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | 触发此组件的扩展名                                                  |
| `detect_files`      | `[]`                                                    | 触发此组件的文件名                                                  |
| `detect_folders`    | `['.terraform']`                                        | 触发此组件的文件夹                                                  |
| `style`             | `'bold 105'`                                            | 此组件的样式。                                                    |
| `disabled`          | `false`                                                 | 示例                                                         |
| `commands`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.               |

### 变量

| 字段        | 示例         | 描述                                   |
| --------- | ---------- | ------------------------------------ |
| version   | `v0.12.24` | The version of `terraform`           |
| workspace | `示例`       | The current Terraform workspace      |
| symbol    |            | Mirrors the value of option `symbol` |
| style\*   |            | Mirrors the value of option `style`  |

\*: 此变量只能作为样式字符串的一部分使用

### 示例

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
