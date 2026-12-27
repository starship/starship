# Raku

The `raku` module shows the currently installed version of [Raku](https://www.raku.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `META6.json` file
- The current directory contains a `.p6`, `.pm6`, `.raku`, `.rakumod` or `.pod6`

### Options

| Option              | Défaut                                           | Description                                                                    |
| ------------------- | ------------------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version-$vm_version )]($style)'` | La chaîne de format pour le module.                                            |
| `version_format`    | `'${raw}'`                                       | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🦋 '`                                          | The symbol used before displaying the version of Raku                          |
| `detect_extensions` | `['p6', 'pm6', 'pod6', 'raku', 'rakumod']`       | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['META6.json']`                                 | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                             | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold 149'`                                     | Le style pour le module.                                                       |
| `disabled`          | `false`                                          | Disables the `raku` module.                                                    |

### Variables

| Variable   | Exemple | Description                            |
| ---------- | ------- | -------------------------------------- |
| version    | `v6.d`  | The version of `raku`                  |
| vm_version | `moar`  | The version of VM `raku` is built on   |
| symbole    |         | Reflète la valeur de l'option `symbol` |
| style\*    |         | Reflète la valeur de l'option `style`  |

### Exemple

```toml
# ~/.config/starship.toml

[raku]
format = 'via [🦪 $version]($style) '
```
