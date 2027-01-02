# Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

By default the module will be shown if any of the following conditions are met:

- The current directory contains a `stack.yaml` file
- The current directory contains a `cabal.project` file
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### 選項

| 選項                  | 預設                                   | 說明                                                 |
| ------------------- | ------------------------------------ | -------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | 此模組的格式。                                            |
| `符號`                | `'λ '`                               | A format string representing the symbol of Haskell |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | 應觸發此模組的副檔名。                                        |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | 應觸發此模組的檔案名稱。                                       |
| `detect_folders`    | `[]`                                 | 應觸發此模組的資料夾名稱。                                      |
| `style`             | `'bold purple'`                      | 這個模組的風格。                                           |
| `disabled`          | `false`                              | Disables the `haskell` module.                     |

### 變數

| 變數           | 範例          | 說明                                                                                      |
| ------------ | ----------- | --------------------------------------------------------------------------------------- |
| version      |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot     | `lts-18.12` | Currently selected Stack snapshot                                                       |
| ghc\_version | `9.2.1`     | Currently installed GHC version                                                         |
| symbol       |             | 對應 `symbol` 選項的設定值                                                                      |
| style\*      |             | 對應 `style` 選項的設定值                                                                       |

\*: 此變數僅能用於 style 字串的一部分
