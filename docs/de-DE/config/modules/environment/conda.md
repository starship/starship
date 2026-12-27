# Conda

The `conda` module shows the current [Conda](https://docs.conda.io/en/latest/) environment, if `$CONDA_DEFAULT_ENV` is set.

> [!TIP] This does not suppress conda's own prompt modifier, you may want to run `conda config --set changeps1 False`.
> If you use [pixi](https://pixi.sh), you can disable pixi's prompt modifier by running `pixi config set shell.change-ps1 false`.

### Optionen

| Option              | Standartwert                           | Beschreibung                                                                                                                                                                                                                                             |
| ------------------- | -------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | Die Anzahl der Verzeichnisse, auf die der Verzeichnisspfad abgeschnitten werden soll, wenn die Umgebung über `conda erstellt wurde -p [path]`. `0` bedeutet keine Kürzung. Beachte auch die Beschreibung für das [`directory`](../core/directory) Modul. |
| `Symbol`            | `'🅒 '`                                | Symbol das vor dem Umgebungsnamen angezeigt wird.                                                                                                                                                                                                        |
| `style`             | `'bold green'`                         | Stil für dieses Modul.                                                                                                                                                                                                                                   |
| `format`            | `'via [$symbol$environment]($style) '` | Das Format für das Modul.                                                                                                                                                                                                                                |
| `ignore_base`       | `true`                                 | Ignores `base` environment when activated.                                                                                                                                                                                                               |
| `detect_env_vars`   | `["!PIXI_ENVIRONMENT_NAME"]`           | Which environment variable(s) should trigger this module. If it's a pixi environment, this module is not being triggered by default.                                                                                                                     |
| `disabled`          | `false`                                | Deaktiviert das `conda`-Modul.                                                                                                                                                                                                                           |

### Variables

| Variable    | Beispiel     | Beschreibung                          |
| ----------- | ------------ | ------------------------------------- |
| environment | `astronauts` | The current conda environment         |
| Symbol      |              | Spiegelt den Wert der Option `symbol` |
| style\*     |              | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[conda]
format = '[$symbol$environment](dimmed green) '
```
