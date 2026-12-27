# Haxe

The `haxe` module shows the currently installed version of [Haxe](https://haxe.org/).
By default the module will be shown if any of the following conditions are met:

- The current directory contains a `haxelib.json`, `hxformat.json` or `.haxerc` file
- The current directory contains a `.haxelib` or a `haxe_libraries` directory
- The current directory contains a file with the `.hx` or `.hxml` extension

### Opzioni

| Opzione             | Default                                        | Descrizione                                                                       |
| ------------------- | ---------------------------------------------- | --------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`           | The format for the module.                                                        |
| `version_format`    | `'v${raw}'`                                    | Il formato della versione. Available vars are `raw`, `major`, `minor`, & `patch`. |
| `detect_extensions` | `['hx', 'hxml']`                               | Quali estensioni dovrebbero attivare questo modulo.                               |
| `detect_files`      | `['haxelib.json', 'hxformat.json', '.haxerc']` | Quali nomi di file dovrebbero attivare questo modulo.                             |
| `detect_folders`    | `['.haxelib', 'haxe_libraries']`               | Quali cartelle dovrebbero attivare questo modulo.                                 |
| `symbol`            | `'⌘ '`                                         | A format string representing the symbol of Haxe.                                  |
| `style`             | `'bold fg:202'`                                | Lo stile per il modulo.                                                           |
| `disabled`          | `false`                                        | Disables the `haxe` module.                                                       |

### Variables

| Variable | Esempio  | Descrizione                          |
| -------- | -------- | ------------------------------------ |
| version  | `v4.2.5` | The version of `haxe`                |
| symbol   |          | Mirrors the value of option `symbol` |
| style\*  |          | Mirrors the value of option `style`  |

\*: This variable can only be used as a part of a style string

### Esempio

```toml
# ~/.config/starship.toml

[haxe]
format = "via [⌘ $version](bold fg:202) "
```
