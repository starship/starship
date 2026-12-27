# Elixir

The `elixir` module shows the currently installed version of [Elixir](https://elixir-lang.org/) and [Erlang/OTP](https://erlang.org/doc/).
By default the module will be shown if any of the following conditions are met:

- Das aktuelle Verzeichnis enthält eine `mix.exs`-Datei.

### Optionen

| Option              | Standartwert                         | Beschreibung                                                              |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module elixir.                                         |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `Symbol`            | `'💧 '`                              | The symbol used before displaying the version of Elixir/Erlang.           |
| `detect_extensions` | `[]`                                 | Which extensions should trigger this module.                              |
| `detect_files`      | `['mix.exs']`                        | Which filenames should trigger this module.                               |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module.                                 |
| `style`             | `'bold purple'`                      | Stil für dieses Modul.                                                    |
| `disabled`          | `false`                              | Disables the `elixir` module.                                             |

### Variables

| Variable    | Beispiel | Beschreibung                          |
| ----------- | -------- | ------------------------------------- |
| version     | `v1.10`  | The version of `elixir`               |
| otp_version |          | The otp version of `elixir`           |
| Symbol      |          | Spiegelt den Wert der Option `symbol` |
| style\*     |          | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[elixir]
symbol = '🔮 '
```
