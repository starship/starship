# Speicherauslastung

Das `memory_usage` Modul zeigt den aktuellen Systemspeicher und die swap-Nutzung an.

Standardmäßig wird die swap-Nutzung angezeigt, wenn der gesamte System-swap nicht Null ist.

> [!TIP] This module is disabled by default.
> Setze in deiner Konfiguration `disabled` auf `false` um es zu aktivieren.

### Optionen

| Option      | Standartwert                              | Beschreibung                                                          |
| ----------- | ----------------------------------------- | --------------------------------------------------------------------- |
| `threshold` | `75`                                      | Speicherauslastung ausblenden, wenn sie unter diesem Prozentsatz ist. |
| `format`    | `'via $symbol[$ram( \| $swap)]($style) '` | Das Format für das Modul.                                             |
| `Symbol`    | `'🐏 '`                                   | Symbol das vor der Speicherauslastung angezeigt wird.                 |
| `style`     | `'white bold dimmed'`                     | Stil für dieses Modul.                                                |
| `disabled`  | `true`                                    | Deaktiviert das `memory_usage`-Modul.                                 |

### Variables

| Variable     | Beispiel      | Beschreibung                                                       |
| ------------ | ------------- | ------------------------------------------------------------------ |
| ram          | `31GiB/65GiB` | The usage/total RAM of the current system memory.                  |
| ram_pct      | `48%`         | The percentage of the current system memory.                       |
| swap\*\*     | `1GiB/4GiB`   | The swap memory size of the current system swap memory file.       |
| swap_pct\*\* | `77%`         | The swap memory percentage of the current system swap memory file. |
| Symbol       | `🐏`          | Spiegelt den Wert der Option `symbol`                              |
| style\*      |               | Spiegelt den Wert der Option `style`                               |

\*: This variable can only be used as a part of a style string \*\*: The SWAP file information is only displayed if detected on the current system

### Beispiel

```toml
# ~/.config/starship.toml

[memory_usage]
disabled = false
threshold = -1
symbol = ' '
style = 'bold dimmed green'
```
