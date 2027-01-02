# Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

By default the module will be shown if any of the following conditions are met:

- Текущий каталог содержит файл `stack.yaml`
- Текущий каталог содержит файл `cabal.project`
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### Опции

| Параметр            | По умолчанию                         | Описание                                           |
| ------------------- | ------------------------------------ | -------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Формат модуля.                                     |
| `symbol`            | `'λ '`                               | A format string representing the symbol of Haskell |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | Which extensions should trigger this module.       |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | Which filenames should trigger this module.        |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module.          |
| `style`             | `'bold purple'`                      | Стиль модуля.                                      |
| `disabled`          | `false`                              | Отключает модуль `haskell`.                        |

### Переменные

| Переменная   | Пример      | Описание                                                                                |
| ------------ | ----------- | --------------------------------------------------------------------------------------- |
| version      |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot     | `lts-18.12` | Currently selected Stack snapshot                                                       |
| ghc\_version | `9.2.1`     | Currently installed GHC version                                                         |
| symbol       |             | Отражает значение параметра `symbol`                                                    |
| style\*      |             | Отражает значение параметра `style`                                                     |

\*: Эта переменная может использоваться только в качестве части строки style
