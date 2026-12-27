# Bun

The `bun` module shows the currently installed version of the [bun](https://bun.sh) JavaScript runtime.
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `bun.lock` file
- The current directory contains a `bun.lockb` file
- The current directory contains a `bunfig.toml` file

### Opções

| Opções              | Padrão                                     | Descrição                                                                 |
| ------------------- | ------------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'`       | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                                | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'🥟 '`                                    | Uma string de formato que representa o símbolo do Bun.                    |
| `detect_extensions` | `[]`                                       | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['bun.lock', 'bun.lockb', 'bunfig.toml']` | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                       | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold red'`                               | O estilo do módulo.                                                       |
| `disabled`          | `false`                                    | Disables the `bun` module.                                                |

### Variáveis

| Variável | Exemplo  | Descrição                         |
| -------- | -------- | --------------------------------- |
| version  | `v0.1.4` | The version of `bun`              |
| symbol   |          | Espelha o valor da opção `symbol` |
| style\*  |          | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

#### Customize the format

```toml
# ~/.config/starship.toml

[bun]
format = 'via [🍔 $version](bold green) '
```
