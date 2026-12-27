# SHLVL

The `shlvl` module shows the current [`SHLVL`](https://tldp.org/LDP/abs/html/internalvariables.html#SHLVLREF) ('shell level') environment variable, if it is set to a number and meets or exceeds the specified threshold.

> [!TIP] This module is disabled by default.
> Setze in deiner Konfiguration `disabled` auf `false` um es zu aktivieren.

### Optionen

| Option          | Standartwert                 | Beschreibung                                                        |
| --------------- | ---------------------------- | ------------------------------------------------------------------- |
| `threshold`     | `2`                          | Display threshold.                                                  |
| `format`        | `'[$symbol$shlvl]($style) '` | Das Format für das Modul.                                           |
| `Symbol`        | `'↕️  '`                     | The symbol used to represent the `SHLVL`.                           |
| `repeat`        | `false`                      | Causes `symbol` to be repeated by the current `SHLVL` amount.       |
| `repeat_offset` | `0`                          | Decrements number of times `symbol` is repeated by the offset value |
| `style`         | `'bold yellow'`              | Stil für dieses Modul.                                              |
| `disabled`      | `true`                       | Disables the `shlvl` module.                                        |

### Variables

| Variable | Beispiel | Beschreibung                          |
| -------- | -------- | ------------------------------------- |
| shlvl    | `3`      | The current value of `SHLVL`          |
| Symbol   |          | Spiegelt den Wert der Option `symbol` |
| style\*  |          | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[shlvl]
disabled = false
format = '$shlvl level(s) down'
threshold = 3
```

Using `repeat` and `repeat_offset` along with `character` module, one can get prompt like `❯❯❯` where last character is colored appropriately for return status code and preceding characters are provided by `shlvl`.

```toml
# ~/.config/starship.toml

[shlvl]
disabled = false
format = '[$symbol]($style)'
repeat = true
symbol = '❯'
repeat_offset = 1
```
