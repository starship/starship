# Google Cloud (`gcloud`)

The `gcloud` module shows the current configuration for [`gcloud`](https://cloud.google.com/sdk/gcloud) CLI.
This is based on the `~/.config/gcloud/active_config` file and the `~/.config/gcloud/configurations/config_{CONFIG NAME}` file and the `CLOUDSDK_CONFIG` env var.
The `CLOUDSDK_CORE_PROJECT` and `CLOUDSDK_COMPUTE_REGION` environment variables, when set, override the `project` and `region` values from the active configuration, mirroring the behavior of `gcloud` itself.

When the module is enabled it will always be active, unless `detect_env_vars` has
been set in which case the module will only be active when one of the
environment variables has been set.

### Opções

| Opções            | Padrão                                                   | Descrição                                                           |
| ----------------- | -------------------------------------------------------- | ------------------------------------------------------------------- |
| `format`          | `'on [$symbol$account(@$domain)(\($region\))]($style) '` | O formato do módulo.                                                |
| `símbolo`         | `'☁️  '`                                                 | O simbolo usado antes de exibir o perfil atual do GCP.              |
| `region_aliases`  | `{}`                                                     | Tabela de aliases de região para exibir além do nome do GCP.        |
| `project_aliases` | `{}`                                                     | Tabela de apelidos do projeto a serem exibidos além do nome do GCP. |
| `detect_env_vars` | `[]`                                                     | Which environmental variables should trigger this module            |
| `style`           | `'bold blue'`                                            | O estilo do módulo.                                                 |
| `disabled`        | `false`                                                  | Disables the `gcloud` module.                                       |

### Variáveis

| Variável | Exemplo       | Descrição                                                          |
| -------- | ------------- | ------------------------------------------------------------------ |
| region   | `us-central1` | A região atual do GCP                                              |
| account  | `foo`         | O perfil atual do GCP                                              |
| domain   | `example.com` | O perfil de domínio atual do GCP                                   |
| project  |               | O projeto atual do GCP                                             |
| active   | `padrão`      | The active config name written in `~/.config/gcloud/active_config` |
| symbol   |               | Espelha o valor da opção `symbol`                                  |
| style\*  |               | Espelha o valor da opção `style`                                   |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplos

#### Exibe conta e projeto

```toml
# ~/.config/starship.toml

[gcloud]
format = 'em [$symbol$account(@$domain)(\($project\))]($style) '
```

#### Exibe apenas o nome da configuração ativa

```toml
# ~/.config/starship.toml

[gcloud]
format = '[$symbol$active]($style) '
style = 'bold yellow'
```

#### Exibir conta e região

```toml
# ~/.config/starship.toml

[gcloud]
symbol = '️🇬️ '
[gcloud.region_aliases]
us-central1 = 'uc1'
asia-northeast1 = 'an1'
```

#### Exibir conta e projeto apelidado

```toml
# ~/.config/starship.toml

[gcloud]
format = 'on [$symbol$account(@$domain)(\($project\))]($style) '
[gcloud.project_aliases]
very-long-project-name = 'vlpn'
```
