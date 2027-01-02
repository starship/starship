# Horário

The `time` module shows the current **local** time.
The `time_format` configuration value is used by the [`jiff`](https://crates.io/crates/jiff) crate to control how the time is displayed. Take a look [at the jiff strftime docs](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) to see what options are available.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções            | Padrão                  | Descrição                                                                                                                                |
| ----------------- | ----------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `format`          | `'at [$time]($style) '` | A string de formato do módulo.                                                                                                           |
| `use_12hr`        | `false`                 | Habilita a formatação de 12 horas                                                                                                        |
| `time_format`     | veja abaixo             | The [jiff format string](https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html) used to format the time.                               |
| `style`           | `'bold yellow'`         | O estilo do módulo time                                                                                                                  |
| `utc_time_offset` | `'local'`               | Define o UTC a ser usado. Either an IANA time zone name or a range from -24 &lt; x &lt; 24. Aceita floats para acomodar timezones 30/45. |
| `disabled`        | `true`                  | Disables the `time` module.                                                                                                              |
| `time_range`      | `'-'`                   | Define o intervalo de tempo o qual o módulo será exibido. O horário deve ser especificado no formato de 24-hours                         |

If `use_12hr` is `true`, then `time_format` defaults to `'%r'`. Otherwise, it defaults to `'%T'`.
Manually setting `time_format` will override the `use_12hr` setting.

### Variáveis

| Variável | Exemplo    | Descrição                        |
| -------- | ---------- | -------------------------------- |
| time     | `13:08:10` | A hora atual.                    |
| style\*  |            | Espelha o valor da opção `style` |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

#### With UTC offset

```toml
# ~/.config/starship.toml

[time]
disabled = false
format = '🕙[\[ $time \]]($style) '
time_format = '%T'
utc_time_offset = '-5'
time_range = '10:00:00-14:00:00'
```

#### With Timezone name

```toml
# ~/.config/starship.toml

[time]
disabled = false
time_format = '%T'
utc_time_offset = 'Europe/Berlin'
```
