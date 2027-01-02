# Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

By default the module will be shown if any of the following conditions are met:

- Das aktuelle Verzeichnis enthält eine `stack.yaml`-Datei
- Das aktuelle Verzeichnis enthält eine `cabal.project`-Datei
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### Optionen

| Option              | Standartwert                         | Beschreibung                                       |
| ------------------- | ------------------------------------ | -------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Das Format für das Modul.                          |
| `Symbol`            | `'λ '`                               | A format string representing the symbol of Haskell |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | Which extensions should trigger this module.       |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | Which filenames should trigger this module.        |
| `detect_folders`    | `[]`                                 | Which folders should trigger this module.          |
| `style`             | `'bold purple'`                      | Stil für dieses Modul.                             |
| `disabled`          | `false`                              | Disables the `haskell` module.                     |

### Variables

| Variable     | Beispiel    | Beschreibung                                                                            |
| ------------ | ----------- | --------------------------------------------------------------------------------------- |
| version      |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot     | `lts-18.12` | Currently selected Stack snapshot                                                       |
| ghc\_version | `9.2.1`     | Currently installed GHC version                                                         |
| Symbol       |             | Spiegelt den Wert der Option `symbol`                                                   |
| style\*      |             | Spiegelt den Wert der Option `style`                                                    |

\*: This variable can only be used as a part of a style string
