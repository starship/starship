# Dotnet

The `dotnet` module shows the relevant version of the [.NET Core SDK](https://dotnet.microsoft.com/) for the current directory. Se o SDK foi predefinido no diretório atual, a versão será exibida. Caso contrário, o módulo
exibe a versão mais recente instalada do SDK.

Por padrão, este módulo só será exibido no seu prompt quando um ou mais dos
seguintes arquivos estiverem presentes no diretório atual:

- `global.json`
- `project.json`
- `Directory.Build.props`
- `Directory.Build.targets`
- `Packages.props`
- `*.csproj`
- `*.fsproj`
- `*.xproj`

Você também precisará do SDK do .NET Core instalado para usá-lo corretamente.

Internamente, este módulo usa um mecanismo próprio para detecção da versão. Typically it is twice as fast
as running `dotnet --version`, but it may show an incorrect version if your .NET project has an
unusual directory layout. If accuracy is more important than speed, you can disable the mechanism by
setting `heuristic = false` in the module options.

The module will also show the Target Framework Moniker
(<https://docs.microsoft.com/en-us/dotnet/standard/frameworks#supported-target-frameworks>)
when there is a `.csproj` file in the current directory.

### Opções

| Opções              | Padrão                                                                                                  | Descrição                                                                 |
| ------------------- | ------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )(🎯 $tfm )]($style)'`                                                          | O formato do módulo.                                                      |
| `version_format`    | `'v${raw}'`                                                                                             | A versão formatada. Available vars are `raw`, `major`, `minor`, & `patch` |
| `símbolo`           | `'.NET '`                                                                                               | O símbolo usado na frente da versão do dotnet.                            |
| `heuristic`         | `true`                                                                                                  | Usa a detecção de versão rápida para manter o starship ligeiro e hábil.   |
| `detect_extensions` | `['csproj', 'fsproj', 'xproj']`                                                                         | Quais extensões devem ativar este módulo.                                 |
| `detect_files`      | `['global.json', 'project.json', 'Directory.Build.props', 'Directory.Build.targets', 'Packages.props']` | Quais nomes de arquivos devem ativar este módulo.                         |
| `detect_folders`    | `[]`                                                                                                    | Quais pastas devem ativar este módulo.                                    |
| `style`             | `'bold blue'`                                                                                           | O estilo do módulo.                                                       |
| `disabled`          | `false`                                                                                                 | Disables the `dotnet` module.                                             |

### Variáveis

| Variável | Exemplo          | Descrição                                         |
| -------- | ---------------- | ------------------------------------------------- |
| version  | `v3.1.201`       | The version of `dotnet` sdk                       |
| tfm      | `netstandard2.0` | O Target Framework Moniker usado no projeto atual |
| symbol   |                  | Espelha o valor da opção `symbol`                 |
| style\*  |                  | Espelha o valor da opção `style`                  |

\*: Esta variável só pode ser usada como parte de uma string de estilo

### Exemplo

```toml
# ~/.config/starship.toml

[dotnet]
symbol = '🥅 '
style = 'green'
heuristic = false
```
