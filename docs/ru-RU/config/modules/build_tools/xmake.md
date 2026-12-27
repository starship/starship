# XMake

The `xmake` module shows the currently installed version of [XMake](https://xmake.io/). By default the module will be activated if any of the following conditions are met:

- Текущий каталог содержит файл `xmake.lua`

### Опции

| Параметр            | По умолчанию                         | Описание                                                                  |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Формат модуля.                                                            |
| `version_format`    | `'v${raw}'`                          | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'△ '`                               | The symbol used before the version of xmake.                              |
| `detect_extensions` | `[]`                                 | Which extensions should trigger this module                               |
| `detect_files`      | `['xmake.lua']`                      | Which filenames should trigger this module                                |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module                                  |
| `style`             | `'bold green'`                       | Стиль модуля.                                                             |
| `disabled`          | `false`                              | Disables the `xmake` module.                                              |

### Переменные

| Переменная | Пример   | Описание                             |
| ---------- | -------- | ------------------------------------ |
| version    | `v2.9.5` | The version of xmake                 |
| symbol     |          | Отражает значение параметра `symbol` |
| style\*    |          | Отражает значение параметра `style`  |

\*: Эта переменная может использоваться только в качестве части строки style
