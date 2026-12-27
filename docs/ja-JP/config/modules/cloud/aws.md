# AWS

The `aws` module shows the current AWS region and profile and an expiration timer when using temporary credentials.
The output of the module uses the `AWS_REGION`, `AWS_DEFAULT_REGION`, and `AWS_PROFILE` env vars and the `~/.aws/config` and `~/.aws/credentials` files as required.

The module will display a profile only if its credentials are present in `~/.aws/credentials` or if a `credential_process`, `sso_start_url`, or `sso_session` are defined in `~/.aws/config`. Alternatively, having any of the `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, or `AWS_SESSION_TOKEN` env vars defined will also suffice, as will the `AWS_CONTAINER_CREDENTIALS_FULL_URI` or `AWS_CONTAINER_CREDENTIALS_RELATIVE_URI` env var set by a credential server.
If the option `force_display` is set to `true`, all available information will be displayed even if no credentials per the conditions above are detected.

When using [aws-vault](https://github.com/99designs/aws-vault) the profile
is read from the `AWS_VAULT` env var and the credentials expiration date
is read from the `AWS_CREDENTIAL_EXPIRATION` or `AWS_SESSION_EXPIRATION` env var.
With `aws-vault exec --server` the profile is still read from `AWS_VAULT`,
and the module is displayed while the credential server is in use.

When using [awsu](https://github.com/kreuzwerker/awsu) the profile
is read from the `AWSU_PROFILE` env var.

When using [AWSume](https://awsu.me) the profile
is read from the `AWSUME_PROFILE` env var and the credentials expiration
date is read from the `AWSUME_EXPIRATION` env var.

When using [saml2aws](https://github.com/Versent/saml2aws) the expiration information obtained from `~/.aws/credentials`
falls back to the `x_security_token_expires` key.

When using [aws-sso-cli](https://github.com/synfinatic/aws-sso-cli) the profile
is read from the `AWS_SSO_PROFILE` env var.

### オプション

| オプション               | デフォルト                                                             | 説明                                                                                                          |
| ------------------- | ----------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `format`            | `'on [$symbol($profile )(\($region\) )(\[$duration\] )]($style)'` | module のフォーマットです。                                                                                           |
| `記号`                | `'☁️  '`                                                          | 現在のAWSプロファイルを表示する前に表示される記号です。                                                                               |
| `region_aliases`    | `{}`                                                              | AWS名に加えて表示するリージョンのエイリアスです。                                                                                  |
| `profile_aliases`   | `{}`                                                              | AWS名に加えて表示するプロファイルのエイリアスです。                                                                                 |
| `style`             | `'bold yellow'`                                                   | モジュールのスタイルです。                                                                                               |
| `expiration_symbol` | `'X'`                                                             | この記号は一時的な資格情報が有効期限切れの場合に表示されます。                                                                             |
| `disabled`          | `false`                                                           | Disables the `AWS` module.                                                                                  |
| `force_display`     | `false`                                                           | If `true` displays info even if `credentials`, `credential_process` or `sso_start_url` have not been setup. |

### 変数

| 変数       | 設定例              | 説明                      |
| -------- | ---------------- | ----------------------- |
| region   | `ap-northeast-1` | 現在のAWSリージョン             |
| profile  | `astronauts`     | 現在のAWSプロファイル            |
| duration | `2h27m20s`       | 一時的な資格情報の有効期限           |
| symbol   |                  | オプション `symbol` の値をミラーする |
| style\*  |                  | オプション `style` の値をミラーする  |

\*: この変数は、スタイル文字列の一部としてのみ使用することができます。

### 設定例

#### すべてを表示

```toml
# ~/.config/starship.toml

[aws]
format = 'on [$symbol($profile )(\($region\) )]($style)'
style = 'bold blue'
symbol = '🅰 '
[aws.region_aliases]
ap-southeast-2 = 'au'
us-east-1 = 'va'
[aws.profile_aliases]
CompanyGroupFrobozzOnCallAccess = 'Frobozz'
```

#### リージョンを表示

```toml
# ~/.config/starship.toml

[aws]
format = 'on [$symbol$region]($style) '
style = 'bold blue'
symbol = '🅰 '
[aws.region_aliases]
ap-southeast-2 = 'au'
us-east-1 = 'va'
```

#### プロファイルを表示

```toml
# ~/.config/starship.toml

[aws]
format = 'on [$symbol$profile]($style) '
style = 'bold blue'
symbol = '🅰 '
[aws.profile_aliases]
Enterprise_Naming_Scheme-voidstars = 'void**'
```
