# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### Opciones

| Opción              | Predeterminado                         | Descripción                                                                                                                                           |
| ------------------- | -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | El número de directorios a los que se debe truncar la ruta de entorno. `0` means no truncation. Also see the [`directory`](../core/directory) module. |
| `simbol`            | `'🅢 '`                                | El símbolo usado antes del nombre del entorno.                                                                                                        |
| `style`             | `'bold blue'`                          | El estilo del módulo.                                                                                                                                 |
| `format`            | `'via [$symbol$environment]($style) '` | El formato del módulo.                                                                                                                                |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                                                          |

### Variables

| Variable    | Ejemplo      | Descripción                            |
| ----------- | ------------ | -------------------------------------- |
| environment | `astronauts` | El entorno de spack actual             |
| symbol      |              | Refleja el valor de la opción `symbol` |
| style\*     |              | Refleja el valor de la opción `style`  |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
