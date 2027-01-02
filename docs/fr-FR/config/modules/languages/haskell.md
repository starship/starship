# Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `stack.yaml` file
- The current directory contains a `cabal.project` file
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### Options

| Option              | Défaut                               | Description                                             |
| ------------------- | ------------------------------------ | ------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                       |
| `symbole`           | `'λ '`                               | Une chaîne de format représentant le symbole de Haskell |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | Les extensions qui déclenchent ce module.               |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | Les fichiers qui activent ce module.                    |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                    |
| `style`             | `'bold purple'`                      | Le style pour le module.                                |
| `disabled`          | `false`                              | Disables the `haskell` module.                          |

### Variables

| Variable     | Exemple     | Description                                                                             |
| ------------ | ----------- | --------------------------------------------------------------------------------------- |
| version      |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot     | `lts-18.12` | L’instantané de Stack sélectionné                                                       |
| ghc\_version | `9.2.1`     | Version de GHC installée                                                                |
| symbole      |             | Reflète la valeur de l'option `symbol`                                                  |
| style\*      |             | Reflète la valeur de l'option `style`                                                   |

\*: Cette variable peut uniquement être utilisée dans une chaine de style
