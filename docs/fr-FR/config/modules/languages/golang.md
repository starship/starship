# Go

The `golang` module shows the currently installed version of [Go](https://golang.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `go.mod` file
- The current directory contains a `go.sum` file
- The current directory contains a `go.work` file
- The current directory contains a `glide.yaml` file
- The current directory contains a `Gopkg.yml` file
- The current directory contains a `Gopkg.lock` file
- The current directory contains a `.go-version` file
- The current directory contains a `Godeps` directory
- The current directory contains a file with the `.go` extension

### Options

| Option              | Défaut                                                                                    | Description                                                                                                |
| ------------------- | ----------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                      | Format du module.                                                                                          |
| `version_format`    | `'v${raw}'`                                                                               | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch`                             |
| `symbole`           | `'🐹 '`                                                                                   | Une chaîne de caractères représentant le symbole de Go.                                                    |
| `detect_extensions` | `['go']`                                                                                  | Les extensions qui déclenchent ce module.                                                                  |
| `detect_files`      | `['go.mod', 'go.sum', 'go.work', 'glide.yaml', 'Gopkg.yml', 'Gopkg.lock', '.go-version']` | Les fichiers qui activent ce module.                                                                       |
| `detect_folders`    | `['Godeps']`                                                                              | Les dossiers qui activent ce module.                                                                       |
| `style`             | `'bold cyan'`                                                                             | Le style pour le module.                                                                                   |
| `not_capable_style` | `'bold red'`                                                                              | The style for the module when the go directive in the go.mod file does not match the installed Go version. |
| `disabled`          | `false`                                                                                   | Disables the `golang` module.                                                                              |

### Variables

| Variable    | Exemple   | Description                                                                                                                                 |
| ----------- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| version     | `v1.12.1` | The version of `go`                                                                                                                         |
| mod_version | `1.16`    | `go` version requirement as set in the go directive of `go.mod`. Will only show if the version requirement does not match the `go` version. |
| symbole     |           | Reflète la valeur de l'option `symbol`                                                                                                      |
| style\*     |           | Reflète la valeur de l'option `style`                                                                                                       |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[golang]
format = 'via [🏎💨 $version](bold cyan) '
```

### Using `mod_version`

```toml
# ~/.config/starship.toml

[golang]
format = 'via [$symbol($version )($mod_version )]($style)'
```
