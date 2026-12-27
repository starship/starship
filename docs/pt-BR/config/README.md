# Configuração

To get started configuring starship, create the following file: `~/.config/starship/config.toml` (or `$XDG_CONFIG_HOME/starship/config.toml` if `XDG_CONFIG_HOME` is set).

```sh
mkdir -p ~/.config/starship && touch ~/.config/starship/config.toml
```

All configuration for starship is done in this [TOML](https://github.com/toml-lang/toml) file:

```toml
# Obtém o preenchimento do editor baseado no esquema de configuração
"$schema" = 'https://starship.rs/config-schema.json'

# Insere uma linha branca entre os prompts do shell
add_newline = true

# Substitui o símbolo '❯' no prompt por  '➜'
[character] # O nome do módulo que estamos configurando é  'character'
success_symbol = '[➜](bold green)' # O 'success_symbol' é definido para  '➜' com a cor 'bold green'

# Desabilita o módulo package, escondendo completamente ele do prompt
[package]
disabled = true
```

### Configuração do Local do Arquivo

Starship searches for its configuration file in the following order on all platforms (including Linux, macOS, and Windows):

1. `$STARSHIP_CONFIG` (if set, Starship will only use this path and will not fall back)
2. `$XDG_CONFIG_HOME/starship/config.toml` (if `XDG_CONFIG_HOME` is set to an absolute path), otherwise `~/.config/starship/config.toml`
3. `~/.config/starship.toml` (legacy fallback)

You can override the configuration file location with the `STARSHIP_CONFIG` environment variable:

```sh
export STARSHIP_CONFIG=~/example/non/default/path/starship.toml
```

Equivalently in PowerShell (Windows) would be adding this line to your `$PROFILE`:

```powershell
$ENV:STARSHIP_CONFIG = "$HOME\example\non\default\path\starship.toml"
```

Or for Cmd (Windows) would be adding this line to your `starship.lua`:

```lua
os.setenv('STARSHIP_CONFIG', 'C:\\Users\\user\\example\\non\\default\\path\\starship.toml')
```

### Logging

By default, starship logs warnings and errors into `$XDG_CACHE_HOME/starship/session_${STARSHIP_SESSION_KEY}.log` (if `XDG_CACHE_HOME` is set to an absolute path), or `~/.cache/starship/session_${STARSHIP_SESSION_KEY}.log` otherwise, on all platforms, where the session key corresponds to an instance of your terminal.
This, however, can be changed using the `STARSHIP_CACHE` environment variable:

```sh
export STARSHIP_CACHE=~/.starship/cache
```

Equivalently in PowerShell (Windows) would be adding this line to your `$PROFILE`:

```powershell
$ENV:STARSHIP_CACHE = "$HOME\AppData\Local\Temp"
```

Or for Cmd (Windows) would be adding this line to your `starship.lua`:

```lua
os.setenv('STARSHIP_CACHE', 'C:\\Users\\user\\AppData\\Local\\Temp')
```

### Terminologia

**Module**: A component in the prompt giving information based on contextual information from your OS. Por exemplo, o "nodejs"módulo exibe a versão do Node.js que está instalada no computador, se o diretório atual for um projeto Node.js.

**Variable**: Smaller sub-components that contain information provided by the module. Por exemplo, a variável "version" no módulo "nodejs"contem a versão atual do Node.js.

By convention, most modules have a prefix of default terminal color (e.g. `via` in "nodejs") and an empty space as a suffix.

### Strings

In TOML syntax, [text values](https://toml.io/en/v1.0.0#string) are declared with `'`, `"`, `'''`, or `"""`.

Os seguintes símbolos de sintaxe do Starship têm uso especial em uma string de formatação e devem ser escapados para exibir como este caractere: `$ [ ] ( )`.

| Símbolo | Tipo                       | Notas                                                            |
| ------- | -------------------------- | ---------------------------------------------------------------- |
| `'`     | string literal             | menos escapando                                                  |
| `"`     | string                     | mais escapando                                                   |
| `'''`   | string literal multi-linha | menos escapando                                                  |
| `"""`   | string multi-linha         | mais escapantes, novas linhas em declarações podem ser ignoradas |

Por exemplo:

```toml
# literal string
format = '☺\☻ '

# regular string
format = "☺\\☻ "

# escaping Starship symbols
format = '\[\$\] '
```

Ao usar quebras de linha, declarações de várias linhas podem ser usadas.
For example, if you want to print a `$` symbol on a new line, the following values for `format` are equivalent:

```toml
# com string literal
format = '''

\$'''

# com string básica multilinha 
format = """

\\$"""

# com string básica
format = "\n\\$"
```

Em strings básicas de várias linhas, newlines podem ser usadas para formatação sem estarem presentes no valor escapado delas.

```toml
format = """
line1\
line1\
line1
line2\
line2\
line2
"""
```

### Format Strings {#format-strings}

As strings de formato são o formato com o qual um módulo imprime todas as suas variáveis.
Most modules have an entry called `format` that configures the display format of the module.
Você pode usar textos, variáveis e grupos de texto em uma string de formato.

#### Variável

A variable contains a `$` symbol followed by the name of the variable.
O nome de uma variável pode conter apenas letras, números e `_`.

Por exemplo:

- `'$version'` is a format string with a variable named `version`.
- `'$git_branch$git_commit'` is a format string with two variables named `git_branch` and `git_commit`.
- `'$git_branch $git_commit'` has the two variables separated with a space.

#### Grupo de Texto

Um grupo de texto é composto de duas partes diferentes.

The first part, which is enclosed in a `[]`, is a [format string](#format-strings).
Você pode adicionar textos, variáveis ou até mesmo grupos de texto aninhados nele.

In the second part, which is enclosed in a `()`, is a [style string](#style-strings). Isso pode ser usado para estilizar a primeira parte.

Por exemplo:

- `'[on](red bold)'` will print a string `on` with bold text colored red.
- `'[⌘ $version](bold green)'` will print a symbol `⌘` followed by the content of variable `version`, with bold text colored green.
- `'[a [b](red) c](green)'` will print `a b c` with `b` red, and `a` and `c` green.

#### Style Strings {#style-strings}

A maioria dos módulos no starship permite que você configure seus estilos de exibição. This is done with an entry (usually called `style`) which is a string specifying the configuration. Aqui estão alguns exemplos de strings de estilo junto com o que elas fazem. For details on the full syntax, consult the [advanced config guide](../advanced-config/).

- `'fg:green bg:blue'` sets green text on a blue background
- `'bg:blue fg:bright-green'` sets bright green text on a blue background
- `'bold fg:27'` sets bold text with [ANSI color](https://i.stack.imgur.com/KTSQa.png) 27
- `'underline bg:#bf5700'` sets underlined text on a burnt orange background
- `'bold italic fg:purple'` sets bold italic purple text
- `''` explicitly disables all styling

Observe que a aparência do estilo será controlada pelo emulador de terminal. Por exemplo, alguns emuladores de terminal irão clarear as cores em vez de colocar o texto em negrito, e alguns temas de cores usam os mesmos valores para as cores normais e brilhantes. Além disso, para obter texto em itálico, seu terminal deve suportar itálico.

#### Formatação de String Condicional

A conditional format string wrapped in `(` and `)` will not render if all variables inside are empty.

Por exemplo:

- `'(@$region)'` will show nothing if the variable `region` is `None` or empty string, otherwise `@` followed by the value of region.
- `'(some text)'` will always show nothing since there are no variables wrapped in the braces.
- When `$combined` is a shortcut for `\[$a$b\]`, `'($combined)'` will show nothing only if `$a` and `$b` are both `None`.
  This works the same as `'(\[$a$b\] )'`.

### Correspondência negativa

Many modules have `detect_extensions`, `detect_files`, and `detect_folders` variables. Estas receberão
listas de strings para coresponder ou não. Opções "negativas", aquelas que não tem correspondencia, são
indicadas com um caractere  '!'. The presence of _any_ negative indicator in the directory
will result in the module not being matched.

As extensões são combinadas com os dois caracteres após o último ponto em um nome de arquivo e os caracteres
após o primeiro ponto em um nome de arquivo. For example, `foo.bar.tar.gz` will be matched
against `bar.tar.gz` and `gz` in the `detect_extensions` variable. Arquivos que o nome começa com um ponto
não são considerados ter nenhuma extensão.

Para ver como isso funciona na prática, você pode combinar TypeScript mas não arquivos MPEG Transport Stream:

```toml
detect_extensions = ['ts', '!video.ts', '!audio.ts']
```
