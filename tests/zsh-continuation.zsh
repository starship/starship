set -e
trap 'print -u2 "Failed at line $LINENO"' ZERR

calls=$(mktemp)
trap 'rm -f "$calls"' EXIT

::STARSHIP::() {
    print -r -- "$* $STARSHIP_CONFIG" >> "$calls"
    print -rn -- "$output"
}

init=$PWD/src/init/starship.zsh
export STARSHIP_CONFIG="first config.toml"
expected="$PWD/$STARSHIP_CONFIG"
output='  %%n $USER $(print expanded)  '
source "$init"
[[ ! -s $calls ]]

cd ..
export STARSHIP_CONFIG=/second.toml
repeat 2; do
    print -rP -v actual -- "$PROMPT2"
    [[ $actual == '  %n $USER $(print expanded)  ' ]]
done
[[ $(<"$calls") == "prompt --continuation $expected" ]]

: > "$calls"
output=''
source "$init"
[[ ! -s $calls ]]
repeat 2; do
    print -rP -v actual -- "$PROMPT2"
    [[ -z $actual ]]
done
[[ $(<"$calls") == 'prompt --continuation /second.toml' ]]

: > "$calls"
unset STARSHIP_CONFIG
STARSHIP_CONFIG=/unexported.toml
source "$init"
print -rP -v actual -- "$PROMPT2"
[[ $(<"$calls") == "prompt --continuation $HOME/.config/starship.toml" ]]
