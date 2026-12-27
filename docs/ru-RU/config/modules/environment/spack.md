# Spack

The `spack` module shows the current [Spack](https://spack.readthedocs.io/en/latest/) environment, if `$SPACK_ENV` is set.

### Опции

| Параметр            | По умолчанию                           | Описание                                                                                                                                                  |
| ------------------- | -------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `truncation_length` | `1`                                    | The number of directories the environment path should be truncated to. `0` означает без усечения. Также смотрите модуль [`directory`](../core/directory). |
| `symbol`            | `'🅢 '`                                | Символ перед названием окружения.                                                                                                                         |
| `style`             | `'bold blue'`                          | Стиль модуля.                                                                                                                                             |
| `format`            | `'via [$symbol$environment]($style) '` | Формат модуля.                                                                                                                                            |
| `disabled`          | `false`                                | Disables the `spack` module.                                                                                                                              |

### Переменные

| Переменная  | Пример       | Описание                             |
| ----------- | ------------ | ------------------------------------ |
| environment | `astronauts` | The current spack environment        |
| symbol      |              | Отражает значение параметра `symbol` |
| style\*     |              | Отражает значение параметра `style`  |

\*: Эта переменная может использоваться только в качестве части строки style

### Пример

```toml
# ~/.config/starship.toml

[spack]
format = '[$symbol$environment](dimmed blue) '
```
