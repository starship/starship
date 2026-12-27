# Fill

The `fill` module fills any extra space on the line with a symbol. If multiple `fill` modules are present in a line they will split the space evenly between them. This is useful for aligning other modules.

### Optionen

| Option     | Standartwert   | Beschreibung                      |
| ---------- | -------------- | --------------------------------- |
| `Symbol`   | `'.'`          | The symbol used to fill the line. |
| `style`    | `'bold black'` | Stil für dieses Modul.            |
| `disabled` | `false`        | Disables the `fill` module        |

### Beispiel

```toml
# ~/.config/starship.toml
format = 'AA $fill BB $fill CC'

[fill]
symbol = '-'
style = 'bold green'
```

Produces a prompt that looks like:

```
AA -------------------------------------------- BB -------------------------------------------- CC
```
