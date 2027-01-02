# Google Cloud (`gcloud`)

The `gcloud` module shows the current configuration for [`gcloud`](https://cloud.google.com/sdk/gcloud) CLI.
This is based on the `~/.config/gcloud/active_config` file and the `~/.config/gcloud/configurations/config_{CONFIG NAME}` file and the `CLOUDSDK_CONFIG` env var.
The `CLOUDSDK_CORE_PROJECT` and `CLOUDSDK_COMPUTE_REGION` environment variables, when set, override the `project` and `region` values from the active configuration, mirroring the behavior of `gcloud` itself.

When the module is enabled it will always be active, unless `detect_env_vars` has
been set in which case the module will only be active when one of the
environment variables has been set.

### Opciones

| Opción            | Predeterminado                                           | Descripción                                                     |
| ----------------- | -------------------------------------------------------- | --------------------------------------------------------------- |
| `format`          | `'on [$symbol$account(@$domain)(\($region\))]($style) '` | El formato del módulo.                                          |
| `simbol`          | `'☁️  '`                                                 | El símbolo usado antes de mostrar el perfil actual de GCP.      |
| `region_aliases`  | `{}`                                                     | Table of region aliases to display instead of the GCP region.   |
| `project_aliases` | `{}`                                                     | Table of project aliases to display instead of the GCP project. |
| `detect_env_vars` | `[]`                                                     | Which environmental variables should trigger this module        |
| `style`           | `'bold blue'`                                            | El estilo del módulo.                                           |
| `disabled`        | `false`                                                  | Disables the `gcloud` module.                                   |

### Variables

| Variable | Ejemplo          | Descripción                                                        |
| -------- | ---------------- | ------------------------------------------------------------------ |
| region   | `us-central1`    | La actual región GCP                                               |
| cuenta   | `foo`            | El perfil actual de GCP                                            |
| dominio  | `example.com`    | El dominio actual del perfil GCP                                   |
| proyecto |                  | El proyecto GCP actual                                             |
| activo   | `predeterminado` | The active config name written in `~/.config/gcloud/active_config` |
| symbol   |                  | Refleja el valor de la opción `symbol`                             |
| style\*  |                  | Refleja el valor de la opción `style`                              |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplos

#### Mostrar cuenta y proyecto

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
```

#### Mostrar solo el nombre de la configuración activa

```toml
# ~/.config/starship.toml

[gcloud]
format = '[$symbol$active]($style) '
style = 'bold yellow'
```

#### Mostrar los alias de cuenta y región

```toml
# ~/.config/starship.toml

[gcloud]
symbol = '️🇬️ '
[gcloud.region_aliases]
us-central1 = 'uc1'
asia-northeast1 = 'an1'
```

#### Mostrar cuenta y proyecto con alias

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
[gcloud.project_aliases]
very-long-project-name = 'vlpn'
```
