# Mercurial State

The `hg_state` module will show in directories which are part of a mercurial
repository, and where there is an operation in progress, such as: _REBASING_,
_BISECTING_, etc.

> [!TIP]
> This module is disabled by default.
> To enable it, set `disabled` to `false` in your configuration file.

### Opções

| Opções       | Padrão                    | Descrição                                                     |
| ------------ | ------------------------- | ------------------------------------------------------------- |
| `merge`      | `'MERGING'`               | A format string displayed when a `merge` is in progress.      |
| `rebase`     | `'REBASING'`              | A format string displayed when a `rebase` is in progress.     |
| `update`     | `'UPDATING'`              | A format string displayed when a `update` is in progress.     |
| `bisect`     | `'BISECTING'`             | A format string displayed when a `bisect` is in progress.     |
| `shelve`     | `'SHELVING'`              | A format string displayed when a `shelve` is in progress.     |
| `graft`      | `'GRAFTING'`              | A format string displayed when a `graft` is in progress.      |
| `transplant` | `'TRANSPLANTING'`         | A format string displayed when a `transplant` is in progress. |
| `histedit`   | `'HISTEDITING'`           | A format string displayed when a `histedit` is in progress.   |
| `style`      | `'bold yellow'`           | O estilo do módulo.                                           |
| `format`     | `'\([$state]($style)\) '` | O formato do módulo.                                          |
| `disabled`   | `true`                    | Disables the `hg_state` module.                               |

### Variáveis

| Variável         | Exemplo    | Descrição                              |
| ---------------- | ---------- | -------------------------------------- |
| state            | `REBASING` | O estado atual do repo                 |
| progress_current | `1`        | O progresso da operação atual          |
| progress_total   | `2`        | O total do progresso da operação atual |
| style\*          |            | Espelha o valor da opção `style`       |

\*: Esta variável só pode ser usada como parte de uma string de estilo
