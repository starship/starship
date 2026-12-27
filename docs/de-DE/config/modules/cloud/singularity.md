# Singularität

The `singularity` module shows the current [Singularity](https://sylabs.io/singularity/) image, if inside a container and `$SINGULARITY_NAME` is set.

### Optionen

| Option     | Standartwert                   | Beschreibung                                     |
| ---------- | ------------------------------ | ------------------------------------------------ |
| `format`   | `'[$symbol\[$env\]]($style) '` | Das Format für das Modul.                        |
| `Symbol`   | `''`                           | A format string displayed before the image name. |
| `style`    | `'bold dimmed blue'`           | Stil für dieses Modul.                           |
| `disabled` | `false`                        | Disables the `singularity` module.               |

### Variables

| Variable | Beispiel     | Beschreibung                          |
| -------- | ------------ | ------------------------------------- |
| env      | `centos.img` | The current Singularity image         |
| Symbol   |              | Spiegelt den Wert der Option `symbol` |
| style\*  |              | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```
