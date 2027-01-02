# Username

Das `username` Modul zeigt den Namen des aktiven Benutzers.
Das Modul wird gezeigt, wenn mindestens einer der folgenden Punkte erfüllt ist:

- The current user is root/admin
- Der aktuelle Benutzer ist nicht der eingeloggte Benutzer
- Der Benutzer ist aktuell via SSH verbunden
- Die Variable `show_always` ist auf true gesetzt
- A non-negated entry in `detect_env_vars` names an environment variable that is set; a negated entry suppresses this module when that environment variable is set

> [!TIP] SSH connection is detected by checking environment variables `SSH_CONNECTION`, `SSH_CLIENT`, and `SSH_TTY`. If your SSH host does not set up these variables, one workaround is to set one of them with a dummy value.

### Optionen

| Option            | Standartwert            | Beschreibung                                              |
| ----------------- | ----------------------- | --------------------------------------------------------- |
| `style_root`      | `'bold red'`            | The style used when the user is root/admin.               |
| `style_user`      | `'bold yellow'`         | Stil wenn der Benutzer nicht unter root läuft.            |
| `detect_env_vars` | `[]`                    | Which environment variable(s) should trigger this module. |
| `format`          | `'[$user]($style) in '` | Das Format für das Modul.                                 |
| `show_always`     | `false`                 | Immer das `username` Modul anzeigen.                      |
| `disabled`        | `false`                 | Deavktiviert das `username` Modul.                        |
| `aliases`         | `{}`                    | Translate system usernames to something else.             |

### Variables

| Variable | Beispiel     | Beschreibung                                                                                |
| -------- | ------------ | ------------------------------------------------------------------------------------------- |
| `style`  | `'red bold'` | Mirrors the value of option `style_root` when root is logged in and `style_user` otherwise. |
| `user`   | `'matchai'`  | The currently logged-in user ID.                                                            |

### Beispiel

#### Always show the username

```toml
# ~/.config/starship.toml

[username]
style_user = 'white bold'
style_root = 'black bold'
format = 'user: [$user]($style) '
disabled = false
show_always = true
aliases = { "corpuser034g" = "matchai" }
```
