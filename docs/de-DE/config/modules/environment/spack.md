# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### Optionen

| Option              | Standartwert                           | Beschreibung                                                                                                                                                                     |
| ------------------- | -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to. `0` bedeutet keine Kürzung. Beachte auch die Beschreibung für das [`directory`](../core/directory) Modul. |
| `Symbol`            | `'🅢 '`                                | Symbol das vor dem Umgebungsnamen angezeigt wird.                                                                                                                                |
| `style`             | `'bold blue'`                          | Stil für dieses Modul.                                                                                                                                                           |
| `format`            | `'via [$symbol$environment]($style) '` | Das Format für das Modul.                                                                                                                                                        |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                                                                                     |

### Variables

| Variable    | Beispiel     | Beschreibung                          |
| ----------- | ------------ | ------------------------------------- |
| environment | `astronauts` | The current spack environment         |
| Symbol      |              | Spiegelt den Wert der Option `symbol` |
| style\*     |              | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
