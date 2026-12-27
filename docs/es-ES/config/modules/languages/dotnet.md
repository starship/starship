# Dotnet

The `dotnet` module shows the relevant version of the [.NET Core SDK](https://dotnet.microsoft.com/) for the current directory. Si el SDK ha sido anclado en el directorio actual, se mostrará la versión fijada. De lo contrario, el módulo muestra la última versión instalada del SDK.

Por defecto, este módulo solo se mostrará en tu prompt cuando uno o más de los siguientes archivos estén presentes en el directorio actual:

- `global.json`
- `project.json`
- `Directory.Build.props`
- `Directory.Build.targets`
- `Packages.props`
- `*.csproj`
- `*.fsproj`
- `*.xproj`

También necesitarás tener instalado el SDK de .NET Core para poder usarlo correctamente.

Internamente, este módulo utiliza su propio mecanismo para la detección de versiones. Typically it is twice as fast
as running `dotnet --version`, but it may show an incorrect version if your .NET project has an
unusual directory layout. If accuracy is more important than speed, you can disable the mechanism by
setting `heuristic = false` in the module options.

The module will also show the Target Framework Moniker
(<https://docs.microsoft.com/en-us/dotnet/standard/frameworks#supported-target-frameworks>)
when there is a `.csproj` file in the current directory.

### Opciones

| Opción              | Predeterminado                                                                                          | Descripción                                                                     |
| ------------------- | ------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------- |
| `format`            | `'via [$symbol($version )(🎯 $tfm )]($style)'`                                                          | El formato del módulo.                                                          |
| `version_format`    | `'v${raw}'`                                                                                             | El formato de versión. Available vars are `raw`, `major`, `minor`, & `patch`    |
| `simbol`            | `'.NET '`                                                                                               | El símbolo usado antes de mostrar la version de dotnet.                         |
| `heuristic`         | `true`                                                                                                  | Usa una detección de versiones más rápida para mantener la nave espacial veloz. |
| `detect_extensions` | `['csproj', 'fsproj', 'xproj']`                                                                         | Qué extensiones deberían activar este módulo.                                   |
| `detect_files`      | `['global.json', 'project.json', 'Directory.Build.props', 'Directory.Build.targets', 'Packages.props']` | Qué nombres de archivo deberían activar este módulo.                            |
| `detect_folders`    | `[]`                                                                                                    | Qué carpetas deberían activar este módulo.                                      |
| `style`             | `'bold blue'`                                                                                           | El estilo del módulo.                                                           |
| `disabled`          | `false`                                                                                                 | Disables the `dotnet` module.                                                   |

### Variables

| Variable | Ejemplo          | Descripción                                                     |
| -------- | ---------------- | --------------------------------------------------------------- |
| version  | `v3.1.201`       | The version of `dotnet` sdk                                     |
| tfm      | `netstandard2.0` | El Target Framework Moniker al que se dirige el proyecto actual |
| symbol   |                  | Refleja el valor de la opción `symbol`                          |
| style\*  |                  | Refleja el valor de la opción `style`                           |

\*: Esta variable solamente puede ser usada como parte de una cadena de caracteres de estilo

### Ejemplo

```toml
# ~/.config/starship.toml

[dotnet]
symbol = '🥅 '
style = 'green'
heuristic = false
```
