# Perl

The `perl` module shows the currently installed version of [Perl](https://www.perl.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `Makefile.PL` or `Build.PL` file
- The current directory contains a `cpanfile` or `cpanfile.snapshot` file
- The current directory contains a `META.json` file or `META.yml` file
- The current directory contains a `.perl-version` file
- The current directory contains a `.pl`, `.pm` or `.pod`

### Opciones

| Opción              | Predeterminado                                                                                           | Descripción                                                                  |
| ------------------- | -------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`                                                                     | La cadena de formato para el módulo.                                         |
| `version_format`    | `'v${raw}'`                                                                                              | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🐪 '`                                                                                                  | El símbolo usado antes de mostrar la versión de Perl                         |
| `detect_extensions` | `['pl', 'pm', 'pod']`                                                                                    | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['Makefile.PL', 'Build.PL', 'cpanfile', 'cpanfile.snapshot', 'META.json', 'META.yml', '.perl-version']` | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                                                                                     | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold 149'`                                                                                             | El estilo del módulo.                                                        |
| `disabled`          | `false`                                                                                                  | Disables the `perl` module.                                                  |

### Variables

| Variable | Ejemplo   | Descripción                            |
| -------- | --------- | -------------------------------------- |
| version  | `v5.26.1` | The version of `perl`                  |
| symbol   |           | Refleja el valor de la opción `symbol` |
| style\*  |           | Refleja el valor de la opción `style`  |

### Ejemplo

```toml
# ~/.config/starship.toml

[perl]
format = 'via [🦪 $version]($style) '
```
