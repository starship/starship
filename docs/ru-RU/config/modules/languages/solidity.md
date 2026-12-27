# Solidity

The `solidity` module shows the currently installed version of [Solidity](https://soliditylang.org/) The module will be shown if any of the following conditions are met:

- The current directory contains a file with the `.sol` extension

### Опции

| Параметр            | По умолчанию                        | Описание                                                                  |
| ------------------- | ----------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version)]($style)'` | Формат модуля.                                                            |
| `version_format`    | `'v${major}.${minor}.${patch}'`     | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbol`            | `'S '`                              | A format string representing the symbol of Solidity                       |
| `compiler`          | `['solc']`                          | The default compiler for Solidity.                                        |
| `detect_extensions` | `['sol']`                           | Which extensions should trigger this module.                              |
| `detect_files`      | `[]`                                | Which filenames should trigger this module.                               |
| `detect_folders`    | `[]`                                | Which folders should trigger this module.                                 |
| `style`             | `'bold blue'`                       | Стиль модуля.                                                             |
| `disabled`          | `false`                             | Disables this module.                                                     |

### Переменные

| Переменная | Пример   | Описание                             |
| ---------- | -------- | ------------------------------------ |
| version    | `v0.8.1` | The version of `solidity`            |
| symbol     |          | Отражает значение параметра `symbol` |
| style\*    |          | Отражает значение параметра `style`  |

\*: Эта переменная может использоваться только в качестве части строки style

### Пример

```toml
# ~/.config/starship.toml
[solidity]
format = "via [S $version](blue bold)"
```
