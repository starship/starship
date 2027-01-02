# Haskell

The `haskell` module finds the current selected GHC version and/or the selected Stack snapshot.

Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `stack.yaml` file
- The current directory contains a `cabal.project` file
- The current directory contains any `.hs`, `.cabal`, or `.hs-boot` file

### Opciones

| Opción              | Predeterminado                       | Descripción                                                |
| ------------------- | ------------------------------------ | ---------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | El formato del módulo.                                     |
| `simbol`            | `'λ '`                               | Una cadena de formato que representa el símbolo de Haskell |
| `detect_extensions` | `['hs', 'cabal', 'hs-boot']`         | Qué extensiones deberían activar este módulo.              |
| `detect_files`      | `['stack.yaml', 'cabal.project']`    | Qué nombres de archivo deberían activar este módulo.       |
| `detect_folders`    | `[]`                                 | Qué carpetas deberían activar este módulo.                 |
| `style`             | `'bold purple'`                      | El estilo del módulo.                                      |
| `disabled`          | `false`                              | Disables the `haskell` module.                             |

### Variables

| Variable     | Ejemplo     | Descripción                                                                             |
| ------------ | ----------- | --------------------------------------------------------------------------------------- |
| version      |             | `ghc_version` or `snapshot` depending on whether the current project is a Stack project |
| snapshot     | `lts-18.12` | Instantánea de Stack seleccionada actualmente                                           |
| ghc\_version | `9.2.1`     | Versión GHC instalada actualmente                                                       |
| symbol       |             | Refleja el valor de la opción `symbol`                                                  |
| style\*      |             | Refleja el valor de la opción `style`                                                   |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo
