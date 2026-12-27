# Singularity

The `singularity` module shows the current [Singularity](https://sylabs.io/singularity/) image, if inside a container
and `$SINGULARITY_NAME` is set.

### Options

| Option     | Défaut                         | Description                                            |
| ---------- | ------------------------------ | ------------------------------------------------------ |
| `format`   | `'[$symbol\[$env\]]($style) '` | Format du module.                                      |
| `symbole`  | `''`                           | Une chaîne de format affichée avant le nom de l'image. |
| `style`    | `'bold dimmed blue'`           | Le style pour le module.                               |
| `disabled` | `false`                        | Disables the `singularity` module.                     |

### Variables

| Variable | Exemple      | Description                            |
| -------- | ------------ | -------------------------------------- |
| env      | `centos.img` | L’image Singularity actuelle           |
| symbole  |              | Reflète la valeur de l'option `symbol` |
| style\*  |              | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```
