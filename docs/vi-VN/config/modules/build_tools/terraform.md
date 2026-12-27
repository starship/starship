# Terraform

The `terraform` module shows the currently selected [Terraform workspace](https://www.terraform.io/docs/language/state/workspaces.html) and version.
It supports both Hashicorp Terraform and OpenTofu for version detection.

> [!TIP]
> By default the Terraform/OpenTofu version is not shown, since this is slow for current versions when a lot of plugins are in use.
> If you still want to enable it, [follow the example shown below](#with-terraform-version).

Mặc định module sẽ được hiển thị nếu có bất kì điều kiện nào dưới đây thoả mãn:

- The current directory contains a `.terraform` folder
- Current directory contains a file with the `.tf`, `.tofu`, `.tfplan` or `.tfstate` extensions

### Các tuỳ chọn

| Tuỳ chọn            | Mặc định                                                | Mô tả                                                                     |
| ------------------- | ------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol$workspace]($style) '`                    | The format string for the module.                                         |
| `version_format`    | `'v${raw}'`                                             | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'💠 '`                                                 | A format string shown before the terraform workspace.                     |
| `detect_extensions` | `['tf', 'tofu', 'tfplan', 'tfstate']`                   | Những tiện ích mở rộng nào sẽ kích hoạt mô-đun này.                       |
| `detect_files`      | `[]`                                                    | Những tên tệp nào sẽ kích hoạt mô-đun này.                                |
| `detect_folders`    | `['.terraform']`                                        | Những thư mục nào sẽ kích hoạt mô-đun này.                                |
| `style`             | `'bold 105'`                                            | Kiểu cho module.                                                          |
| `disabled`          | `false`                                                 | Disables the `terraform` module.                                          |
| `commands`          | `[ [ 'terraform', 'version' ], [ 'tofu', 'version' ] ]` | How to detect what the Terraform version is.                              |

### Các biến

| Biến      | Ví dụ      | Mô tả                           |
| --------- | ---------- | ------------------------------- |
| version   | `v0.12.24` | The version of `terraform`      |
| workspace | `ví dụ`    | The current Terraform workspace |
| symbol    |            | Giá trị ghi đè của `style`      |
| style\*   |            | Giá trị ghi đè của `style`      |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Ví dụ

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
