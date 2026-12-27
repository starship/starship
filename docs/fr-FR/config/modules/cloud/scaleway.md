# Scaleway

The `scaleway` module shows the current Scaleway configuration: active profile,
organization, project, [zone](https://www.scaleway.com/en/docs/console/account/reference-content/regions-and-zones/), region and API URL.
It follows the [scaleway SDK](https://github.com/scaleway/scaleway-sdk-go) config file resolution
(`$SCW_CONFIG_PATH` then `$XDG_CONFIG_HOME/scw/config.{yaml,yml}`, then `$HOME/.config/scw/config.{yaml,yml}`),
merging the active profile's settings over the root ones.

The module will display when a Scaleway configuration is set (any of the
following) and credentials are available (`SCW_ACCESS_KEY`/`SCW_SECRET_KEY` or
`access_key`/`secret_key` in the config file), unless `force_display` is set to
`true`:

- `SCW_DEFAULT_ORGANIZATION_ID` environment variable
- `SCW_DEFAULT_PROJECT_ID` environment variable
- `SCW_DEFAULT_REGION` environment variable
- `SCW_DEFAULT_ZONE` environment variable
- `SCW_PROFILE` environment variable
- `SCW_API_URL` environment variable
- or a Scaleway config file containing any of these settings

### Options

| Option                 | Défaut                                          | Description                                                 |
| ---------------------- | ----------------------------------------------- | ----------------------------------------------------------- |
| `format`               | `"on [$symbol($profile )(\($zone\) )]($style)"` | Format du module.                                           |
| `symbole`              | `'☁️  '`                                        | The symbol used before displaying the Scaleway information. |
| `style`                | `'purple'`                                      | Le style pour le module.                                    |
| `organization_aliases` |                                                 | Table of aliases for organization IDs.                      |
| `project_aliases`      |                                                 | Table of aliases for project IDs.                           |
| `region_aliases`       |                                                 | Table of aliases for regions.                               |
| `zone_aliases`         |                                                 | Table of aliases for zones.                                 |
| `api_url_aliases`      |                                                 | Table of aliases for API URLs.                              |
| `force_display`        | `false`                                         | If `true` displays info even if no credentials are set.     |
| `disabled`             | `true`                                          | Disables the `scaleway` module.                             |

### Variables

| Variable     | Exemple                    | Description                                  |
| ------------ | -------------------------- | -------------------------------------------- |
| profile      | `production`               | The active Scaleway profile                  |
| organization | `11111111-1111-1111-...`   | The organization ID, or its alias if defined |
| project      | `11111111-1111-1111-...`   | The project ID, or its alias if defined      |
| zone         | `fr-par-1`                 | The default zone, or its alias if defined    |
| region       | `fr-par`                   | The default region, or its alias if defined  |
| api_url      | `https://api.scaleway.com` | The API URL, or its alias if defined         |
| symbole      |                            | Reflète la valeur de l'option `symbol`       |
| style\*      |                            | Reflète la valeur de l'option `style`        |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[scaleway]
format = 'on [$symbol($profile )($project )(\[$zone\] )]($style) '
style = 'violet bold'
symbol = '☁️ '

[scaleway.project_aliases]
'11111111-1111-1111-1111-111111111111' = 'my-project'

[scaleway.region_aliases]
'fr-par' = '🇫🇷'
'nl-ams' = '🇳🇱'

[scaleway.zone_aliases]
'fr-par-1' = '🗼'
'nl-ams-1' = '🌷'
```
