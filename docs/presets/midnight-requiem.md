[Return to Presets](./#midnight-requiem)

# Midnight Requiem Preset

_A symphony of shadows, written in code._

Midnight Requiem is a Gothic-inspired preset featuring a carefully crafted palette of muted amethyst, withered rose, haunted emerald, and antique gold.

Independent rounded segments and a split prompt layout combine a dark, understated aesthetic with everyday functionality.

The left-hand prompt displays the current directory, Git branch, and repository status, while the right-hand prompt displays relevant programming language versions and a clock.

Language segments remain hidden when their respective runtime versions are unavailable, keeping the prompt clean and uncluttered.

![Screenshot of Midnight Requiem preset](/presets/img/midnight-requiem.png)

### Prerequisites

- A [Nerd Font](https://www.nerdfonts.com/) installed and enabled in your terminal
- Emoji support in your terminal
- A shell that supports right-sided prompts for the complete split layout

### Configuration

```sh
starship preset midnight-requiem -o ~/.config/starship.toml
```

[Click to download TOML](/presets/toml/midnight-requiem.toml){download}

<<< @/public/presets/toml/midnight-requiem.toml
