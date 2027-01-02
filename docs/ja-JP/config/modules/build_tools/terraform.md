# Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both HashiCorp Terraform and OpenTofu for version detection.

> [!TIP]
> By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

デフォルトでは次の条件のいずれかが満たされると、モジュールが表示されます。

- The current directory contains a `.terraform` folder
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### オプション

| オプション               | デフォルト                                                   | 説明                                                                  |
| ------------------- | ------------------------------------------------------- | ------------------------------------------------------------------- |
| `format`            | `'via [$symbol$workspace]($style) '`                    | モジュールのフォーマット文字列。                                                    |
| `version_format`    | `'v${raw}'`                                             | バージョンのフォーマット。 Available vars are `raw`, `major`, `minor`, & `patch` |
| `記号`                | `'💠 '`                                                 | ワークスペースの前に表示されるフォーマット文字列。                                           |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | どの拡張子がこのモジュールをアクティブにするか                                             |
| `detect_files`      | `[]`                                                    | どのファイル名がこのモジュールをアクティブにするか                                           |
| `detect_folders`    | `['.terraform']`                                        | どのフォルダーがこのモジュールをアクティブにするか                                           |
| `style`             | `'bold 105'`                                            | モジュールのスタイルです。                                                       |
| `disabled`          | `false`                                                 | Disables the `terraform` module.                                    |
| `commands`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.                        |

### 変数

| 変数        | 設定例        | 説明                         |
| --------- | ---------- | -------------------------- |
| version   | `v0.12.24` | The version of `terraform` |
| workspace | `デフォルト`    | 現在のTerraformワークスペース        |
| symbol    |            | オプション `symbol` の値をミラーする    |
| style\*   |            | オプション `style` の値をミラーする     |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### With Terraform Version {#with-terraform-version}

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$version $workspace]($style) '
```

#### Terraform バージョン表示なし

```toml
# ~/.config/starship.toml

[terraform]
format = 'via [$symbol$workspace]($style) '
```
