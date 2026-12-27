# VCS

> Зверніть увагу, що модуль є стандартно увімкненим, але **не** є у списку стандартних модулів, оскільки це була б суттєва зміна.
> Крім того, точний формат модуля може змінитися в майбутньому, наприклад, для обробки вирівнювання праворуч.

Модуль `vcs` показує поточну активну систему контролю версій (VCS).
Модуль буде показаний тільки в тому випадку, якщо налаштована VCS зараз використовується.

### Параметри

| Параметр         | Стандартно                                                  | Опис                                                    |
| ---------------- | ----------------------------------------------------------- | ------------------------------------------------------- |
| `order`          | `["git", "jj", "hg", "pijul", "fossil"]`                    | Порядок в якому потрібно шукати VCS.                    |
| `fossil_modules` | `"$fossil_branch$fossil_metrics"`                           | Модулі для показу, коли знайдено репозиторій Fossil.    |
| `git_modules`    | `"$git_branch$git_commit$git_state$git_metrics$git_status"` | Модулі для показу, коли знайдено репозиторій Git.       |
| `hg_modules`     | `"$hg_branch$hg_state"`                                     | Модулі для показу, коли знайдено репозиторій Mercurial. |
| `jj_modules`     | `"$jj_bookmark$jj_change$jj_metrics$jj_status"`             | Modules to show when a Jujutsu repository is found.     |
| `pijul_modules`  | `"$pijul_channel"`                                          | Модулі для показу, коли знайдено репозиторій Pijul.     |
| `disabled`       | `false`                                                     | Вимикає модуль `vcs`.                                   |

### Приклад

```toml
# ~/.config/starship.toml

[vcs]
# Шукатиме Git, а потім Pijul, якщо Git не знайдено, але не шукатиме інші VCS.
order = [
  "git",
  "pijul",
]
# Тут можна включити будь-який модуль (крім самого `$vcs`, щоб уникнути нескінченних циклів).
git_modules = "$git_branch${custom.foo}"

# Дивіться документацію для власних модулів
[custom.foo]
command = 'echo foo'
detect_files = ['foo']
when = ''' test "$HOME" = "$PWD" '''
format = ' transcending [$output]($style)'
```
