# Lua

The `lua` module shows the currently installed version of [Lua](http://www.lua.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `.lua-version` file
- The current directory contains a `lua` directory
- The current directory contains a file with the `.lua` extension

### Options

| Option              | Défaut                               | Description                                                                      |
| ------------------- | ------------------------------------ | -------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | Format du module.                                                                |
| `version_format`    | `'v${raw}'`                          | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch`   |
| `symbole`           | `'🌙 '`                              | Une chaîne de caractères représentant le symbole de Lua.                         |
| `detect_extensions` | `['lua']`                            | Les extensions qui déclenchent ce module.                                        |
| `detect_files`      | `['.lua-version']`                   | Les fichiers qui activent ce module.                                             |
| `detect_folders`    | `['lua']`                            | Les dossiers qui activent ce module.                                             |
| `style`             | `'bold blue'`                        | Le style pour le module.                                                         |
| `lua_binary`        | `'lua'`                              | Configure le binaire lua que Starship exécute lors de l'obtention de la version. |
| `disabled`          | `false`                              | Disables the `lua` module.                                                       |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v5.4.0` | The version of `lua`                   |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[lua]
format = 'via [🌕 $version](bold blue) '
```
