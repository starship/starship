# Singularity

The `singularity` module shows the current [Singularity](https://sylabs.io/singularity/) image, if inside a container
and `$SINGULARITY_NAME` is set.

### Opciones

| Opción     | Predeterminado                 | Descripción                                                         |
| ---------- | ------------------------------ | ------------------------------------------------------------------- |
| `format`   | `'[$symbol\[$env\]]($style) '` | El formato del módulo.                                              |
| `simbol`   | `''`                           | Una cadena de formato que se muestra antes del nombre de la imagen. |
| `style`    | `'bold dimmed blue'`           | El estilo del módulo.                                               |
| `disabled` | `false`                        | Disables the `singularity` module.                                  |

### Variables

| Variable | Ejemplo      | Descripción                            |
| -------- | ------------ | -------------------------------------- |
| env      | `centos.img` | La imagen de Singularity actual        |
| symbol   |              | Refleja el valor de la opción `symbol` |
| style\*  |              | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[singularity]
format = '[📦 \[$env\]]($style) '
```
