# Julia

The `julia` module shows the currently installed version of [Julia](https://julialang.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `Project.toml` file
- The current directory contains a `Manifest.toml` file
- The current directory contains a file with the `.jl` extension

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['jl']`                             | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['Project.toml', 'Manifest.toml']`  | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `symbole`           | `'ஃ '`                               | Une chaîne de caractères représentant le symbole de Julia.                     |
| `style`             | `'bold purple'`                      | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `julia` module.                                                   |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v1.4.0` | The version of `julia`                 |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[julia]
symbol = '∴ '
```
