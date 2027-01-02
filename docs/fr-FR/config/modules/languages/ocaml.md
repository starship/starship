# OCaml

The `ocaml` module shows the currently installed version of [OCaml](https://ocaml.org/).
Par défaut, le module sera affiché si l’une de ces conditions est remplie:

- The current directory contains a file with `.opam` extension or `_opam` directory
- The current directory contains a `esy.lock` directory
- The current directory contains a `dune` or `dune-project` file
- The current directory contains a `jbuild` or `jbuild-ignore` file
- The current directory contains a `.merlin` file
- The current directory contains a file with `.ml`, `.mli`, `.re` or `.rei` extension

### Options

| Option                    | Défaut                                                                   | Description                                                                    |
| ------------------------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------------------ |
| `format`                  | `'via [$symbol($version )(\($switch_indicator$switch_name\) )]($style)'` | La chaîne de format pour le module.                                            |
| `version_format`          | `'v${raw}'`                                                              | Le format de la version. Available vars are `raw`, `major`, `minor`, & `patch` |
| `symbole`                 | `'🐫 '`                                                                  | Le symbole utilisé avant d'afficher la version de OCaml.                       |
| `global_switch_indicator` | `''`                                                                     | La chaîne de caractères utilisée pour représenter le commutateur OPAM global.  |
| `local_switch_indicator`  | `'*'`                                                                    | La chaîne de caractères utilisée pour représenter le commutateur OPAM local.   |
| `detect_extensions`       | `['opam', 'ml', 'mli', 're', 'rei']`                                     | Les extensions qui déclenchent ce module.                                      |
| `detect_files`            | `['dune', 'dune-project', 'jbuild', 'jbuild-ignore', '.merlin']`         | Les fichiers qui activent ce module.                                           |
| `detect_folders`          | `['_opam', 'esy.lock']`                                                  | Les dossiers qui activent ce module.                                           |
| `style`                   | `'bold yellow'`                                                          | Le style pour le module.                                                       |
| `disabled`                | `false`                                                                  | Disables the `ocaml` module.                                                   |

### Variables

| Variable         | Exemple      | Description                                                                              |
| ---------------- | ------------ | ---------------------------------------------------------------------------------------- |
| version          | `v4.10.0`    | The version of `ocaml`                                                                   |
| switch_name      | `my-project` | The active OPAM switch                                                                   |
| switch_indicator |              | Mirrors `global_switch_indicator` or `local_switch_indicator` for the active OPAM switch |
| symbole          |              | Reflète la valeur de l'option `symbol`                                                   |
| style\*          |              | Reflète la valeur de l'option `style`                                                    |

\*: Cette variable peut uniquement être utilisée dans une chaine de style

### Exemple

```toml
# ~/.config/starship.toml

[ocaml]
format = 'via [🐪 $version]($style) '
```
