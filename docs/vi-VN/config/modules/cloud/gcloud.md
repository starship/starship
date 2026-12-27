# Google Cloud (`gcloud`)

The `gcloud` module shows the current configuration for [`gcloud`](https://cloud.google.com/sdk/gcloud) CLI.
This is based on the `~/.config/gcloud/active_config` file and the `~/.config/gcloud/configurations/config_{CONFIG NAME}` file and the `CLOUDSDK_CONFIG` env var.
The `CLOUDSDK_CORE_PROJECT` and `CLOUDSDK_COMPUTE_REGION` environment variables, when set, override the `project` and `region` values from the active configuration, mirroring the behavior of `gcloud` itself.

When the module is enabled it will always be active, unless `detect_env_vars` has been set in which case the module will only be active when one of the environment variables has been set.

### Các tuỳ chọn

| Tuỳ chọn          | Mặc định                                                 | Mô tả                                                             |
| ----------------- | -------------------------------------------------------- | ----------------------------------------------------------------- |
| `format`          | `'on [$symbol$account(@$domain)(\($region\))]($style) '` | Định dạng cho module.                                             |
| `symbol`          | `'☁️  '`                                                 | Kí hiệu sử dụng hiển thị trước profile GCP hiện tại.              |
| `region_aliases`  | `{}`                                                     | Bảng ánh xạ của các bí danh của region để hiển thị ngoài tên GCP. |
| `project_aliases` | `{}`                                                     | Table of project aliases to display in addition to the GCP name.  |
| `detect_env_vars` | `[]`                                                     | Which environmental variables should trigger this module          |
| `style`           | `'bold blue'`                                            | Kiểu cho module.                                                  |
| `disabled`        | `false`                                                  | Vô hiệu mô đun `gcloud`.                                          |

### Các biến

| Biến    | Ví dụ         | Mô tả                                                                |
| ------- | ------------- | -------------------------------------------------------------------- |
| region  | `us-central1` | Region GCP hiện tại                                                  |
| account | `foo`         | Profile hiện tại của GCP                                             |
| domain  | `example.com` | The current GCP profile domain                                       |
| project |               | Dự án hiện tại của GCP                                               |
| active  | `ví dụ`       | Tên cấu hình có hiệu lực viết trong `~/.config/gcloud/active_config` |
| symbol  |               | Giá trị ghi đè của `style`                                           |
| style\* |               | Giá trị ghi đè của `style`                                           |

\*: Biến này có thể chỉ được sử dụng như một phần của style string

### Các ví dụ

#### Hiển thị tài khoản và dự án

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
```

#### Chỉ hiển thị tên cấu hình hiệu lực

```toml
# ~/.config/starship.toml

[gcloud]
format = '[$symbol$active]($style) '
style = 'bold yellow'
```

#### Hiển thị tài khoản và bí danh khu vực

```toml
# ~/.config/starship.toml

[gcloud]
symbol = '️🇬️ '
[gcloud.region_aliases]
us-central1 = 'uc1'
asia-northeast1 = 'an1'
```

#### Display account and aliased project

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
[gcloud.project_aliases]
very-long-project-name = 'vlpn'
```
