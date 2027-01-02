# OCamlz

The `ocaml` module shows the currently installed version of [OCaml](https://ocaml.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a file with `.opam` extension or `_opam` directory
- The current directory contains a `esy.lock` directory
- The current directory contains a `dune` or `dune-project` file
- The current directory contains a `jbuild` or `jbuild-ignore` file
- The current directory contains a `.merlin` file
- The current directory contains a file with `.ml`, `.mli`, `.re` or `.rei` extension

### Opciones

| Opción                    | Predeterminado                                                           | Descripción                                                                  |
| ------------------------- | ------------------------------------------------------------------------ | ---------------------------------------------------------------------------- |
| `format`                  | `'via [$symbol($version )(\($switch_indicator$switch_name\) )]($style)'` | La cadena de formato para el módulo.                                         |
| `version_format`          | `'v${raw}'`                                                              | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`                  | `'🐫 '`                                                                  | El símbolo usado antes de mostrar la versión de OCaml.                       |
| `global_switch_indicator` | `''`                                                                     | La cadena de formato usada para representar el interruptor global de OPAM.   |
| `local_switch_indicator`  | `'*'`                                                                    | La cadena de formato usada para representar el interruptor local de OPAM.    |
| `detect_extensions`       | `['opam', 'ml', 'mli', 're', 'rei']`                                     | Qué extensiones deberían activar este módulo.                                |
| `detect_files`            | `['dune', 'dune-project', 'jbuild', 'jbuild-ignore', '.merlin']`         | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`          | `['_opam', 'esy.lock']`                                                  | Qué carpetas deberían activar este módulo.                                   |
| `style`                   | `'bold yellow'`                                                          | El estilo del módulo.                                                        |
| `disabled`                | `false`                                                                  | Disables the `ocaml` module.                                                 |

### Variables

| Variable         | Ejemplo      | Descripción                                                                              |
| ---------------- | ------------ | ---------------------------------------------------------------------------------------- |
| version          | `v4.10.0`    | The version of `ocaml`                                                                   |
| switch_name      | `my-project` | El interruptor OPAM activo                                                               |
| switch_indicator |              | Mirrors `global_switch_indicator` or `local_switch_indicator` for the active OPAM switch |
| symbol           |              | Refleja el valor de la opción `symbol`                                                   |
| style\*          |              | Refleja el valor de la opción `style`                                                    |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[ocaml]
format = 'via [🐪 $version]($style) '
```
