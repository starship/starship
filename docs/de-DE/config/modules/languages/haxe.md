# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### Optionen

| Option              | Standartwert                                   | Beschreibung                                                              |
| ------------------- | ---------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`           | Das Format für das Modul.                                                 |
| `version_format`    | `'v${raw}'`                                    | The version format. Available vars are `raw`, `major`, `minor`, & `patch` |
| `detect_extensions` | `['hx', 'hxml']`                               | Which extensions should trigger this module.                              |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | Which filenames should trigger this module.                               |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | Which folders should trigger this module.                                 |
| `Symbol`            | `'⌘ '`                                         | A format string representing the symbol of Haxe.                          |
| `style`             | `'bold fg:202'`                                | Stil für dieses Modul.                                                    |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                               |

### Variables

| Variable | Beispiel | Beschreibung                          |
| -------- | -------- | ------------------------------------- |
| version  | `v4.2.5` | The version of `haxe`                 |
| Symbol   |          | Spiegelt den Wert der Option `symbol` |
| style\*  |          | Spiegelt den Wert der Option `style`  |

\*: This variable can only be used as a part of a style string

### Beispiel

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
