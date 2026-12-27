# Vagrant

The `vagrant` module shows the currently installed version of [Vagrant](https://www.vagrantup.com/).
Por padrão o módulo vai exibir se uma das condições a seguir for atendida:

- The current directory contains a `Vagrantfile` file

### Opções

| Opções              | Padrão                               | Descrição                                                                 |
| ------------------- | ------------------------------------ | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )]($style)'` | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                          | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'⍱ '`                               | Um formato de string que representa o simbolo do Vagrant.                 |
| `detect_extensions` | `[]`                                 | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['Vagrantfile']`                    | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                 | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'cyan bold'`                        | O estilo do módulo.                                                       |
| `disabled`          | `false`                              | Disables the `vagrant` module.                                            |

### Variáveis

| Variável | Exemplo          | Descrição                         |
| -------- | ---------------- | --------------------------------- |
| version  | `Vagrant 2.2.10` | The version of `Vagrant`          |
| symbol   |                  | Espelha o valor da opção `symbol` |
| style\*  |                  | Espelha o valor da opção `style`  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[vagrant]
format = 'via [⍱ $version](bold white) '
```
