# R

The `rlang` module shows the currently installed version of [R](https://www.r-project.org/). The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.R` extension.
- The current directory contains a file with the `.Rd` extension.
- The current directory contains a file with the `.Rmd` extension.
- The current directory contains a file with the `.Rproj` extension.
- The current directory contains a file with the `.Rsx` extension.
- The current directory contains a `DESCRIPTION` file
- The current directory contains a `.Rproj.user` folder

### Опции

| Параметр            | По умолчанию                         | Описание                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Формат модуля.                                                            |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'📐 '`                              | A format string representing the symbol of R.                             |
| `style`             | `'blue bold'`                        | Стиль модуля.                                                             |
| `detect_extensions` | `['R', 'Rd', 'Rmd', 'Rproj', 'Rsx']` | Which extensions should trigger this module                               |
| `detect_files`      | `['DESCRIPTION']`                    | Which filenames should trigger this module                                |
| `detect_folders`    | `['.Rproj.user']`                    | Which folders should trigger this module                                  |
| `disabled`          | `false`                              | Disables the `rlang` module.                                              |

### Переменные

| Переменная | Пример        | Описание                             |
| ---------- | ------------- | ------------------------------------ |
| version    | `v4.0.5`      | The version of `R`                   |
| symbol     |               | Отражает значение параметра `symbol` |
| style      | `'blue bold'` | Отражает значение параметра `style`  |

### Пример

```toml
# ~/.config/starship.toml

[rlang]
format = 'with [📐 $version](blue bold) '
```
