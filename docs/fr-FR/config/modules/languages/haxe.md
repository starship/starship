# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### Options

| Option              | Défaut                                         | Description                                                                    |
| ------------------- | ---------------------------------------------- | ------------------------------------------------------------------------------ |
| `format`            | `'via [$symbol($version )]($style)'`           | Format du module.                                                              |
| `version_format`    | `'v${raw}'`                                    | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | Les extensions qui déclenchent ce module.                                      |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | Les fichiers qui activent ce module.                                           |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | Les dossiers qui activent ce module.                                           |
| `symbole`           | `'⌘ '`                                         | A format string representing the symbol of Haxe.                               |
| `style`             | `'bold fg:202'`                                | Le style pour le module.                                                       |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                                    |

### Variables

| Variable | Exemple  | Description                            |
| -------- | -------- | -------------------------------------- |
| version  | `v4.2.5` | The version of `haxe`                  |
| symbole  |          | Reflète la valeur de l'option `symbol` |
| style\*  |          | Reflète la valeur de l'option `style`  |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
