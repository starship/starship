# Pijul Channel

The `pijul_channel` module shows the active channel of the repo in your current directory.

> [!TIP] This module is disabled by default.
> Setze in deiner Konfiguration `disabled` auf `false` um es zu aktivieren.

### Optionen

| Option              | Standartwert                      | Beschreibung                                                                         |
| ------------------- | --------------------------------- | ------------------------------------------------------------------------------------ |
| `Symbol`            | `' '`                            | The symbol used before the pijul channel name of the repo in your current directory. |
| `style`             | `'bold purple'`                   | Stil für dieses Modul.                                                               |
| `format`            | `'on [$symbol$channel]($style) '` | Das Format für das Modul.                                                            |
| `truncation_length` | `2^63 - 1`                        | Truncates the pijul channel name to `N` graphemes                                    |
| `truncation_symbol` | `'…'`                             | The symbol used to indicate a branch name was truncated.                             |
| `disabled`          | `true`                            | Disables the `pijul` module.                                                         |
