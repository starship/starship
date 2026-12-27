# Raku

The `raku` module shows the currently installed version of [Raku](https://www.raku.org/).
Por defecto, el módulo se mostrará si se cumplen cualquiera de las siguientes condiciones:

- The current directory contains a `META6.json` file
- The current directory contains a `.p6`, `.pm6`, `.raku`, `.rakumod` or `.pod6`

### Opciones

| Opción              | Predeterminado                                   | Descripción                                                                  |
| ------------------- | ------------------------------------------------ | ---------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version-$vm_version )]($style)'` | La cadena de formato para el módulo.                                         |
| `version_format`    | `'${raw}'`                                       | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch` |
| `simbol`            | `'🦋 '`                                          | El símbolo usado antes de mostrar la versión de Raku                         |
| `detect_extensions` | `['p6', 'pm6', 'pod6', 'raku', 'rakumod']`       | Qué extensiones deberían activar este módulo.                                |
| `detect_files`      | `['META6.json']`                                 | Qué nombres de archivo deberían activar este módulo.                         |
| `detect_folders`    | `[]`                                             | Qué carpetas deberían activar este módulo.                                   |
| `style`             | `'bold 149'`                                     | El estilo del módulo.                                                        |
| `disabled`          | `false`                                          | Disables the `raku` module.                                                  |

### Variables

| Variable   | Ejemplo | Descripción                            |
| ---------- | ------- | -------------------------------------- |
| version    | `v6.d`  | The version of `raku`                  |
| vm_version | `moar`  | The version of VM `raku` is built on   |
| symbol     |         | Refleja el valor de la opción `symbol` |
| style\*    |         | Refleja el valor de la opción `style`  |

### Ejemplo

```toml
# ~/.config/starship.toml

[raku]
format = 'via [🦪 $version]($style) '
```
