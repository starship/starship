# Elixir

The `elixir` module shows the currently installed version of [Elixir](https://elixir-lang.org/) and [Erlang/OTP](https://erlang.org/doc/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `mix.exs` file.

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module elixir.                                                       |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'💧 '`                              | Le symbole utilisé avant d'afficher la version d'Elixir/Erlang.                |
| `detect_extensions` | `[]`                                 | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['mix.exs']`                        | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold purple'`                      | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `elixir` module.                                                  |

### Variables

| Variable    | Exemple | Description                            |
| ----------- | ------- | -------------------------------------- |
| version     | `v1.10` | The version of `elixir`                |
| otp_version |         | The otp version of `elixir`            |
| symbole     |         | Reflète la valeur de l'option `symbol` |
| style\*     |         | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[elixir]
symbol = '🔮 '
```
