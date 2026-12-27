# Zig

By default the `zig` module shows the currently installed version of [Zig](https://ziglang.org/).
Le module sera affiché si l'une de ces conditions est remplie:

- The current directory contains a `.zig` file

### Options

| Option              | Défaut                               | Description                                                                    |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'↯ '`                               | Le symbole utilisé avant d'afficher la version de Zig.                         |
| `style`             | `'bold yellow'`                      | Le style pour le module.                                                       |
| `disabled`          | `false`                              | Disables the `zig` module.                                                     |
| `detect_extensions` | `['zig']`                            | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `[]`                                 | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                 | Les dossiers qui activent ce module.                                           |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v0.6.0` | The version of `zig`                   |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[zig]
symbol = '⚡️ '
```
