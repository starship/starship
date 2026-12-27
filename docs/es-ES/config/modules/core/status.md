# Estado

The `status` module displays the exit code of the previous command.
If $success_symbol is empty (default), the module will be shown only if the exit code is not `0`.
El código de estado se convertirá a un entero con signo de 32 bits.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opciones

| Opción                      | Predeterminado                                                                 | Descripción                                                             |
| --------------------------- | ------------------------------------------------------------------------------ | ----------------------------------------------------------------------- |
| `format`                    | `'[$symbol$status]($style) '`                                                  | El formato del módulo                                                   |
| `simbol`                    | `'❌'`                                                                          | El símbolo mostrado en el error del programa                            |
| `success_symbol`            | `''`                                                                           | El símbolo mostrado en el éxito del programa                            |
| `not_executable_symbol`     | `'🚫'`                                                                         | El símbolo mostrado cuando el archivo no es ejecutable                  |
| `not_found_symbol`          | `'🔍'`                                                                         | El símbolo mostrado cuando no se encuentra el comando                   |
| `sigint_symbol`             | `'🧱'`                                                                         | El símbolo mostrado en SIGINT (Ctrl + c)                                |
| `signal_symbol`             | `'⚡'`                                                                          | El símbolo mostrado en cualquier señal                                  |
| `style`                     | `'bold red'`                                                                   | El estilo del módulo.                                                   |
| `success_style`             |                                                                                | The style used on program success (defaults to `style` if unset).       |
| `failure_style`             |                                                                                | The style used on program failure (defaults to `style` if unset).       |
| `recognize_signal_code`     | `true`                                                                         | Habilita el mapeo de señales desde el código de salida                  |
| `map_symbol`                | `false`                                                                        | Habilita el mapeo de símbolos desde el código de salida                 |
| `pipestatus`                | `false`                                                                        | Habilita el reporte de pipstatus                                        |
| `pipestatus_separator`      | <code>&vert;</code>                                                            | El símbolo usado para separar segmentos de pipestatus (soporta formato) |
| `pipestatus_format`         | `'\[$pipestatus\] => [$symbol$common_meaning$signal_name$maybe_int]($style) '` | El formato del módulo cuando el comando es un pipeline                  |
| `pipestatus_segment_format` |                                                                                | When specified, replaces `format` when formatting pipestatus segments   |
| `disabled`                  | `true`                                                                         | Disables the `status` module.                                           |

### Variables

| Variable       | Ejemplo | Descripción                                                                                  |
| -------------- | ------- | -------------------------------------------------------------------------------------------- |
| estado         | `127`   | El código de salida del último comando                                                       |
| hex_status     | `0x7F`  | El código de salida del último comando en hexadecimal                                        |
| int            | `127`   | El código de salida del último comando                                                       |
| common_meaning | `ERROR` | Comprobación del código si no es una señal                                                   |
| signal_number  | `9`     | Número de señal correspondiente al código de salida, sólo si está señalizado                 |
| signal_name    | `KILL`  | Nombre de la señal correspondiente al código de salida, sólo si está señalizada              |
| maybe_int      | `7`     | Contiene el número de código de salida cuando no se ha encontrado ningún significado         |
| pipestatus     |         | Rendering of in pipeline programs' exit codes, this is only available in pipestatus_format   |
| symbol         |         | Refleja el valor de la opción `symbol`                                                       |
| style\*        |         | Mirrors the value of option `success_style` on program success and `failure_style` otherwise |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[status]
style = 'bg:blue'
symbol = '🔴 '
success_symbol = '🟢 SUCCESS'
format = '[\[$symbol$common_meaning$signal_name$maybe_int\]]($style) '
map_symbol = true
disabled = false
```
