# Google Cloud (`gcloud`)

The `gcloud` module shows the current configuration for [`gcloud`](https://cloud.google.com/sdk/gcloud) CLI.
This is based on the `~/.config/gcloud/active_config` file and the `~/.config/gcloud/configurations/config_{CONFIG NAME}` file and the `CLOUDSDK_CONFIG` env var.
The `CLOUDSDK_CORE_PROJECT` and `CLOUDSDK_COMPUTE_REGION` environment variables, when set, override the `project` and `region` values from the active configuration, mirroring the behavior of `gcloud` itself.

When the module is enabled it will always be active, unless `detect_env_vars` has
been set in which case the module will only be active when one of the
environment variables has been set.

### Options

| Option            | Défaut                                                   | Description                                                     |
| ----------------- | -------------------------------------------------------- | --------------------------------------------------------------- |
| `format`          | `'on [$symbol$account(@$domain)(\($region\))]($style) '` | Format du module.                                               |
| `symbole`         | `'☁️  '`                                                 | Le symbole affiché avant le profil GCP actuel.                  |
| `region_aliases`  | `{}`                                                     | Table of region aliases to display instead of the GCP region.   |
| `project_aliases` | `{}`                                                     | Table of project aliases to display instead of the GCP project. |
| `detect_env_vars` | `[]`                                                     | Which environmental variables should trigger this module        |
| `style`           | `'bold blue'`                                            | Le style pour le module.                                        |
| `disabled`        | `false`                                                  | Disables the `gcloud` module.                                   |

### Variables

| Variable | Exemple       | Description                                                        |
| -------- | ------------- | ------------------------------------------------------------------ |
| region   | `us-central1` | La région GCP actuelle                                             |
| account  | `foo`         | Le profil GCP actuel                                               |
| domain   | `exemple.com` | Le domaine du profil GCP actuel                                    |
| project  |               | Le projet GCP actuel                                               |
| active   | `défaut`      | The active config name written in `~/.config/gcloud/active_config` |
| symbole  |               | Reflète la valeur de l'option `symbol`                             |
| style\*  |               | Reflète la valeur de l'option `style`                              |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemples

#### Afficher le compte et le projet

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
```

#### Afficher uniquement le nom de la configuration active

```toml
# ~/.config/starship.toml

[gcloud]
format = '[$symbol$active]($style) '
style = 'bold yellow'
```

#### Afficher le compte et la région aliasée

```toml
# ~/.config/starship.toml

[gcloud]
symbol = '️🇬️ '
[gcloud.region_aliases]
us-central1 = 'uc1'
asia-northeast1 = 'an1'
```

#### Afficher le compte et le projet aliasée

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
[gcloud.project_aliases]
very-long-project-name = 'vlpn'
```
