# Конда

The `conda` module shows the current [Conda](https://docs.conda.io/en/latest/) environment, if `$CONDA_DEFAULT_ENV` is set.

> [!TIP] This does not suppress conda's own prompt modifier, you may want to run `conda config --set changeps1 False`.
> If you use [pixi](https://pixi.sh), you can disable pixi's prompt modifier by running `pixi config set shell.change-ps1 false`.

### Опции

| Параметр            | По умолчанию                           | Описание                                                                                                                                                                                                            |
| ------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | Количество каталогов, в которых путь к окружению должен быть усечен, если окружение было создано через `conda create -p [path]`. `0` означает без усечения. Также смотрите модуль [`directory`](../core/directory). |
| `symbol`            | `'🅒 '`                                | Символ перед названием окружения.                                                                                                                                                                                   |
| `style`             | `'bold green'`                         | Стиль модуля.                                                                                                                                                                                                       |
| `format`            | `'via [$symbol$environment]($style) '` | Формат модуля.                                                                                                                                                                                                      |
| `ignore_base`       | `true`                                 | Ignores `base` environment when activated.                                                                                                                                                                          |
| `detect_env_vars`   | `["!PIXI_ENVIRONMENT_NAME"]`           | Which environment variable(s) should trigger this module. If it's a pixi environment, this module is not being triggered by default.                                                                                |
| `disabled`          | `false`                                | Отключает модуль `conda`.                                                                                                                                                                                           |

### Переменные

| Переменная  | Пример       | Описание                             |
| ----------- | ------------ | ------------------------------------ |
| environment | `astronauts` | The current conda environment        |
| symbol      |              | Отражает значение параметра `symbol` |
| style\*     |              | Отражает значение параметра `style`  |

\*: Эта переменная может использоваться только в качестве части строки style

### Пример

```toml
# ~/.config/starship.toml

[conda]
format = '[$symbol$environment](dimmed green) '
```
