# V

The `vlang` module shows you your currently installed version of [V](https://vlang.io/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a file with `.v` extension
- The current directory contains a `v.mod`, `vpkg.json` or `.vpkg-lock.json` file

### Options

| Option              | Défaut                                       | Description                                                                    |
| ------------------- | -------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`         | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                                  | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`           | `'V '`                                       | Une chaîne de caractères représentant le symbole de V                          |
| `detect_extensions` | `['v']`                                      | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['v.mod', 'vpkg.json', '.vpkg-lock.json' ]` | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `[]`                                         | Les dossiers qui activent ce module.                                           |
| `style`             | `'blue bold'`                                | Le style pour le module.                                                       |
| `disabled`          | `false`                                      | Disables the `vlang` module.                                                   |

### Variables

| Variable | Exemple | Description                            |
| -------- | ------- | -------------------------------------- |
| version  | `v0.2`  | The version of `v`                     |
| symbole  |         | Reflète la valeur de l'option `symbol` |
| style\*  |         | Reflète la valeur de l'option `style`  |

### Exemple

```toml
# ~/.config/starship.toml
[vlang]
format = 'via [V $version](blue bold) '
```
