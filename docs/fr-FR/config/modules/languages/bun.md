# Bun

The `bun` module shows the currently installed version of the [bun](https://bun.sh) JavaScript runtime.
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `bun.lock` file
- The current directory contains a `bun.lockb` file
- The current directory contains a `bunfig.toml` file

### Options

| Option              | Défaut                                     | Description                                                                    |
| ------------------- | ------------------------------------------ | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`       | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                                | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'🥟 '`                                    | A format string representing the symbol of Bun.                                |
| `detect_extensions` | `[]`                                       | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                       | Les dossiers qui activent ce module.                                           |
| `style`             | `'bold red'`                               | Le style pour le module.                                                       |
| `disabled`          | `false`                                    | Disables the `bun` module.                                                     |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v0.1.4` | The version of `bun`                   |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

#### Customize the format

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```
