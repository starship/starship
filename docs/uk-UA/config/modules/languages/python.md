# Python

Модуль `python` показує поточну встановлену версію [Python](https://www.python.org/) і поточне [віртуальне середовище Python](https://docs.python.org/tutorial/venv.html), якщо воно активоване.

Якщо `pyenv_version_name` має значення `true`, показуватиметься назва версії pyenv. В іншому випадку буде показано номер версії з `python --version`.

Типово, модуль показується, якщо виконується будь-яка з наступних умов:

- Поточна тека містить файл `.python-version`
- Поточна тека містить файл `Pipfile`
- Поточна тека містить файл `__init__.py`
- Поточна тека містить файл `pyproject.toml`
- Поточна тека містить файл `requirements.txt`
- Поточна тека містить файл `setup.py`
- Поточна тека містить файл `tox.ini`
- Поточна тека містить файл `.py`.
- Поточна тека містить файли з розширенням `.ipynb`.
- The `VIRTUAL_ENV` environment variable is set

### Параметри

| Параметр             | Стандартно                                                                                                   | Опис                                                                                     |
| -------------------- | ------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------- |
| `format`             | `'via [${symbol}${pyenv_prefix}(${version} )(\($virtualenv\) )]($style)'`                                    | Формат модуля.                                                                           |
| `version_format`     | `'v${raw}'`                                                                                                  | Формат версії. Доступні змінні `raw`, `major`, `minor` та `patch`                        |
| `символ`             | `'🐍 '`                                                                                                      | Формат рядка, що представляє символ Python                                               |
| `style`              | `'yellow bold'`                                                                                              | Стиль модуля.                                                                            |
| `pyenv_version_name` | `false`                                                                                                      | Використовувати pyenv для отримання версії Python                                        |
| `pyenv_prefix`       | `'pyenv '`                                                                                                   | Префікс перед версією pyenv, показується якщо pyenv використовується                     |
| `python_binary`      | `['python', 'python3', 'python2']`                                                                           | Налаштовує бінарні файли python, які Starship буде використовувати для отримання версії. |
| `detect_extensions`  | `['py', 'ipynb']`                                                                                            | Які розширення повинні запускати цей модуль                                              |
| `detect_files`       | `['.python-version', 'Pipfile', '__init__.py', 'pyproject.toml', 'requirements.txt', 'setup.py', 'tox.ini']` | Назви файлів, які активують модуль                                                       |
| `detect_folders`     | `[]`                                                                                                         | Назви тек, що активують модуль                                                           |
| `detect_env_vars`    | `['VIRTUAL_ENV']`                                                                                            | Які змінні середовища повинні запускати цей модуль                                       |
| `generic_venv_names` | `[]`                                                                                                         | Які імена venv слід замінити на імʼя батьківської теки.                                  |
| `disabled`           | `false`                                                                                                      | Вимикає модуль `python`.                                                                 |

> [!TIP] Порада
> Змінна `python_binary` приймає значення одне з:
>
> - рядок (напр. `'python3'`),
> - список рядків (наприклад, `['python', 'python3']`)
> - список списків рядків, що представляють команди з необовʼязковими аргументами (наприклад, `[['mise', 'exec', '--', 'python'], ['python3']]`)
>
> Starship буде намагатися виконати кожну налаштовану команду, доки не отримає результат.
> Arguments configured in `python_binary` are passed before the automatically
> appended `--version` argument.
>
> Стандартні значення та порядок для `python_binary` було вибрано так, щоб спочатку ідентифікувати версію Python у середовищах virtualenv/conda (які наразі все ще додають python, незалежно від того, чи вказує він на `python3` чи на `python2`). Це може мати побічний ефект: якщо у вас все ще встановлено системний Python 2, він може бути обраний перед будь-яким Python 3 (принаймні в дистрибутивах Linux, які завжди містять символічне посилання `/usr/bin/python` на Python 2). Якщо ви більше не працюєте з Python 2, але не можете видалити системний Python 2, змінивши його на `'python3'`, вам потрібно приховати будь-яку версію Python 2, див. приклад нижче.

### Змінні

| Змінна       | Приклад         | Опис                                                                               |
| ------------ | --------------- | ---------------------------------------------------------------------------------- |
| version      | `'v3.8.1'`      | Версія `python`                                                                    |
| symbol       | `'🐍 '`         | Віддзеркалює значення параметра `style`                                            |
| style        | `'yellow bold'` | Віддзеркалює значення параметра `style`                                            |
| pyenv_prefix | `'pyenv '`      | Віддзеркалює значення параметра `pyenv_prefix`                                     |
| virtualenv   | `'venv'`        | Поточна назва `virtualenv` або батьківська, якщо збігається з `generic_venv_names` |

### Приклад

```toml
# ~/.config/starship.toml

[python]
symbol = '👾 '
pyenv_version_name = true
```

```toml
# ~/.config/starship.toml

[python]
# Використання лише `python3` для отримання версії.
python_binary = 'python3'
```

```toml
# ~/.config/starship.toml

[python]
# Не запускати файли з розширенням py
detect_extensions = []
```

```toml
# ~/.config/starship.toml

[python]
# Потенційно небезпечно: `uv` може запускати будь-який бінарний файл у теці `.venv/bin/python` без запиту користувача
python_binary = [['uv', 'run', '--no-python-downloads', '--no-project', 'python']]
```

```toml
# ~/.config/starship.toml

[python]
# Не запускати файли з розширенням py
detect_extensions = []
```
