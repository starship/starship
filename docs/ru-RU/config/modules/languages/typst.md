# Typst

The `typst` module shows the current installed version of Typst used in a project.

By default, the module will be shown if any of the following conditions are met:

- Текущий каталог содержит файл `template.typ`
- The current directory contains any `*.typ` file

### Опции

| Параметр            | По умолчанию                         | Описание                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Формат модуля.                                                            |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'t '`                               | A format string representing the symbol of Typst                          |
| `style`             | `'bold #0093A7'`                     | Стиль модуля.                                                             |
| `detect_extensions` | `['typ']`                            | Which extensions should trigger this module.                              |
| `detect_files`      | `['template.typ']`                   | Which filenames should trigger this module.                               |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module.                                 |
| `disabled`          | `false`                              | Disables the `typst` module.                                              |

### Переменные

| Переменная    | Пример         | Описание                                        |
| ------------- | -------------- | ----------------------------------------------- |
| version       | `v0.9.0`       | The version of `typst`, alias for typst_version |
| typst_version | `по умолчанию` | The current Typst version                       |
| symbol        |                | Отражает значение параметра `symbol`            |
| style\*       |                | Отражает значение параметра `style`             |

\*: Эта переменная может использоваться только в качестве части строки style
