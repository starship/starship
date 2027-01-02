# Google Cloud (`gcloud`)

The `gcloud` module shows the current configuration for [`gcloud`](https://cloud.google.com/sdk/gcloud) CLI.
This is based on the `~/.config/gcloud/active_config` file and the `~/.config/gcloud/configurations/config_{CONFIG NAME}` file and the `CLOUDSDK_CONFIG` env var.
The `CLOUDSDK_CORE_PROJECT` and `CLOUDSDK_COMPUTE_REGION` environment variables, when set, override the `project` and `region` values from the active configuration, mirroring the behavior of `gcloud` itself.

When the module is enabled it will always be active, unless `detect_env_vars` has
been set in which case the module will only be active when one of the
environment variables has been set.

### オプション

| オプション             | デフォルト                                                    | 説明                                                              |
| ----------------- | -------------------------------------------------------- | --------------------------------------------------------------- |
| `format`          | `'on [$symbol$account(@$domain)(\($region\))]($style) '` | module のフォーマットです。                                               |
| `記号`              | `'☁️  '`                                                 | 現在のGCPプロファイルを表示する前に表示される記号です。                                   |
| `region_aliases`  | `{}`                                                     | Table of region aliases to display instead of the GCP region.   |
| `project_aliases` | `{}`                                                     | Table of project aliases to display instead of the GCP project. |
| `detect_env_vars` | `[]`                                                     | このモジュールを活性化する環境変数です。                                            |
| `style`           | `'bold blue'`                                            | モジュールのスタイルです。                                                   |
| `disabled`        | `false`                                                  | Disables the `gcloud` module.                                   |

### 変数

| 変数      | 設定例           | 説明                                                                 |
| ------- | ------------- | ------------------------------------------------------------------ |
| region  | `us-central1` | 現在のGCPリージョン                                                        |
| account | `foo`         | 現在のGCPプロファイル                                                       |
| domain  | `example.com` | 現在のGCPプロファイルのドメイン                                                  |
| project |               | 現在のGCPプロジェクト                                                       |
| active  | `デフォルト`       | The active config name written in `~/.config/gcloud/active_config` |
| symbol  |               | オプション `symbol` の値をミラーする                                            |
| style\* |               | オプション `style` の値をミラーする                                             |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### アカウントとプロジェクトを表示

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
```

#### アクティブな設定名のみ表示

```toml
# ~/.config/starship.toml

[gcloud]
format = '[$symbol$active]($style) '
style = 'bold yellow'
```

#### アカウントとエイリアスされたリージョンを表示する

```toml
# ~/.config/starship.toml

[gcloud]
symbol = '️🇬️ '
[gcloud.region_aliases]
us-central1 = 'uc1'
asia-northeast1 = 'an1'
```

#### アカウントとエイリアスされたプロジェクトを表示

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
[gcloud.project_aliases]
very-long-project-name = 'vlpn'
```
