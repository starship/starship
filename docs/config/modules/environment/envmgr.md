# Envmgr

The `envmgr` module shows the active [envmgr](https://github.com/andradev-io/environment-manager)
profile and the current config server, as `envmgr:<profile> cfg:<server>`. A server
with write access ends in `!`. The module is hidden when there is neither.

Only names are shown: never variable values, URLs or keys, and any character
other than `A-Z`, `a-z`, `0-9`, `.`, `_` and `-` is removed. No program is run.

The profile is read from `ENVMGR_PROFILE`. The config server is the first of:

1. `ENVMGR_CONFIG_SERVER`
2. `env-url`, if `ENVMGR_CONFIG_URL` is set
3. the `config-server.current` file in the envmgr home, which is also the only
   source of write access

The envmgr home is `ENVMGR_HOME`, or else the `envmgr` directory in `%APPDATA%`
(Windows), `~/Library/Application Support` (macOS) or `$XDG_CONFIG_HOME`,
falling back to `~/.config` (other systems).

## Options

| Option         | Default                                                                      | Description                                                   |
| -------------- | ---------------------------------------------------------------------------- | ------------------------------------------------------------- |
| `format`       | `'([envmgr:$profile]($style) )([cfg:$server$write_symbol]($server_style) )'` | The format for the module.                                    |
| `style`        | `'bold yellow'`                                                              | The style for the module.                                     |
| `write_style`  | `'bold red'`                                                                 | The style of the config server when it has write access.      |
| `write_symbol` | `'!'`                                                                        | The symbol shown after a config server that has write access. |
| `disabled`     | `false`                                                                      | Disables the `envmgr` module.                                 |

## Variables

| Variable       | Example | Description                                          |
| -------------- | ------- | ---------------------------------------------------- |
| profile        | `dev`   | The name of the active profile                       |
| server         | `home`  | The name of the current config server                |
| write_symbol   | `!`     | Mirrors `write_symbol`, only with write access       |
| style\*        |         | Mirrors the value of option `style`                  |
| server_style\* |         | `write_style` with write access, and `style` without |

*: This variable can only be used as a part of a style string

## Example

```toml
# ~/.config/starship.toml

[envmgr]
style = 'bold blue'
write_symbol = ' (write)'
```
