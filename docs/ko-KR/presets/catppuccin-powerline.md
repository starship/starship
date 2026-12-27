[프리셋으로 돌아가기](./#catppuccin-powerline)

# Catppuccin Powerline 프리셋

이 프리셋은 [Catppuccin](https://github.com/catppuccin/catppuccin) 테마 팔레트를 사용하여 [Gruvbox Rainbow](./gruvbox-rainbow.md)를 최소한으로 수정한 버전입니다.

![Catppuccin Powerline 프리셋 스크린샷](/presets/img/catppuccin-powerline.png)

### 준비 사항

- 터미널에 [Nerd Font](https://www.nerdfonts.com/) 설치 및 활성화

### 설정

```sh
starship preset catppuccin-powerline -o ~/.config/starship.toml
```

By default this preset uses the Mocha flavour of Catppuccin, but you can specify any of the flavours by modifying the value of `palette`:

- `catppuccin_mocha`
- `catppuccin_frappe`
- `catppuccin_macchiato`
- `catppuccin_latte`

The [Ayu](https://github.com/ayu-theme/ayu-colors) color palette is also included, in all three of its official flavors:

- `ayu_mirage`
- `ayu_dark`
- `ayu_light`

> [!NOTE]
> [Ghostty](https://ghostty.org)'s built-in terminal theme named plain `Ayu` is the **Dark** flavor of Ayu, not Mirage. Ghostty ships `Ayu Mirage` and `Ayu Light` as separately named themes. Match `palette` to whichever one your terminal is using.

[클릭하여 TOML 다운로드](/presets/toml/catppuccin-powerline.toml)

<<< @/public/presets/toml/catppuccin-powerline.toml
