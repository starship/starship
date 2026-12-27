# Helm

The `helm` module shows the currently installed version of [Helm](https://helm.sh/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `helmfile.yaml` file
- The current directory contains a `Chart.yaml` file

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `[]`                                 | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['helmfile.yaml', 'Chart.yaml']`    | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |
| `symbole`           | `'⎈ '`                               | Une chaîne de format représentant le symbole de Helm.                          |
| `style`             | `'bold white'`                       | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `helm` module.                                                    |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v3.1.1` | The version of `helm`                  |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[helm]
format = 'via [⎈ $version](bold white) '
```
