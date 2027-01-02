# Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

By default the module will be shown if any of the following conditions are met:

- The current directory contains a `stack.yaml` file
- The current directory contains a `cabal.project` file
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### Opzioni

| Opzione             | Default                              | Descrizione                                           |
| ------------------- | ------------------------------------ | ----------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | The format for the module.                            |
| `symbol`            | `'λ '`                               | A format string representing the symbol of Haskell    |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | Quali estensioni dovrebbero attivare questo modulo.   |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | Quali nomi di file dovrebbero attivare questo modulo. |
| `detect_folders`    | `[]`                                 | Quali cartelle dovrebbero attivare questo modulo.     |
| `style`             | `'bold purple'`                      | Lo stile per il modulo.                               |
| `disabled`          | `false`                              | Disables the `haskell` module.                        |

### Variables

| Variable     | Esempio     | Descrizione                                                                             |
| ------------ | ----------- | --------------------------------------------------------------------------------------- |
| version      |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot     | `lts-18.12` | Currently selected Stack snapshot                                                       |
| ghc\_version | `9.2.1`     | Currently installed GHC version                                                         |
| symbol       |             | Mirrors the value of option `symbol`                                                    |
| style\*      |             | Mirrors the value of option `style`                                                     |

\*: This variable can only be used as a part of a style string
