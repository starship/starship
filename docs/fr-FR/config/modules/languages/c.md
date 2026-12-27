# C

The `c` module shows some information about your C compiler. By default
the module will be shown if the current directory contains a `.c` or `.h`
file.

### Options

| Option              | Défaut                                                                        | Description                                                                    |
| ------------------- | ----------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version(-$name) )]($style)'`                                  | La chaîne de format pour le module.                                            |
| `version_format`    | `'v${raw}'`                                                                   | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'C '`                                                                        | Le symbole utilisé avant d’afficher les détails du compilateur                 |
| `detect_extensions` | `['c', 'h']`                                                                  | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `[]`                                                                          | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                                                          | Les dossiers qui activent ce module.                                           |
| `commandes`         | `[ [ 'cc', '--version' ], [ 'gcc', '--version' ], [ 'clang', '--version' ] ]` | Comment détecter quel est le compilateur                                       |
| `style`             | `'bold 149'`                                                                  | Le style pour le module.                                                       |
| `disabled`          | `false`                                                                       | Disables the `c` module.                                                       |

### Variables

| Variable | Exemple | Description                            |
| -------- | ------- | -------------------------------------- |
| name     | clang   | Le nom du compilateur                  |
| version  | 13.0.0  | La version du compilateur              |
| symbole  |         | Reflète la valeur de l'option `symbol` |
| style    |         | Reflète la valeur de l'option `style`  |

### Commandes

The `commands` option accepts a list of commands to determine the compiler version and name.

Each command is represented as a list of the executable name, followed by its arguments, usually something like `['mycc', '--version']`. Starship essayera d'exécuter chaque commande jusqu'à obtenir un résultat sur STDOUT.

If a C compiler is not supported by this module, you can request it by [raising an issue on GitHub](https://github.com/starship/starship/issues/new/choose).

### Exemple

```toml
# ~/.config/starship.toml

[c]
format = 'via [$name $version]($style)'
```
