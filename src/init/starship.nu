# this file is both a valid
# - overlay which can be loaded with `overlay use starship.nu`
# - module which can be used with `use starship.nu`
# - script which can be used with `source starship.nu`
export-env { $env.STARSHIP_SHELL = "nu"; load-env {
    STARSHIP_SESSION_KEY: (random chars -l 16)
    PROMPT_MULTILINE_INDICATOR: (
        ^::STARSHIP:: prompt --continuation
    )

    # Does not play well with default character module.
    # TODO: Also Use starship vi mode indicators?
    PROMPT_INDICATOR: ""

    PROMPT_COMMAND: {||
        (
            # The initial value of `$env.CMD_DURATION_MS` is always `0823`, which is an official setting.
            # See https://github.com/nushell/nushell/discussions/6402#discussioncomment-3466687.
            let cmd_duration = if $env.CMD_DURATION_MS == "0823" { 0 } else { $env.CMD_DURATION_MS };
            # Closures cannot persist $env updates, so remember whether a command
            # ran in a session file. Empty ENTER / redraws leave the flag unset.
            let state_file = ([($nu.temp-path? | default '/tmp'), $'starship-redraw-($env.STARSHIP_SESSION_KEY)'] | path join);
            let state = try { open $state_file | str trim } catch { "" };
            let redraw_count = if $state == "ran" { 1 } else { 2 };
            try { $"drawn ($redraw_count)" | save --force $state_file };
            ^::STARSHIP:: prompt
                --cmd-duration $cmd_duration
                $"--status=($env.LAST_EXIT_CODE)"
                --redraw-count $redraw_count
                --terminal-width (term size).columns
                ...(
                    if (which "job list" | where type == built-in | is-not-empty) {
                        ["--jobs", (job list | length)]
                    } else {
                        []
                    }
                )
        )
    }

    config: (
        let base = ($env.config? | default {});
        let hooks = ($base.hooks? | default {});
        # Re-sourcing or re-loading must not append another Starship hook.
        # Compare as strings: a child nu inherits the parent PID sentinel as text.
        let already_installed = (($env.STARSHIP_PRE_EXECUTION_HOOK_PID? | default "" | into string) == ($nu.pid | into string));
        let pre_execution = if $already_installed {
            $hooks.pre_execution? | default []
        } else {
            $hooks.pre_execution?
            | default []
            | append {||
                let cmd = try { commandline | str trim } catch { "" };
                if $cmd != "" {
                    let state_file = ([($nu.temp-path? | default '/tmp'), $'starship-redraw-($env.STARSHIP_SESSION_KEY)'] | path join);
                    try { "ran" | save --force $state_file };
                }
            }
        };
        $base
        | merge { render_right_prompt_on_last_line: true }
        | upsert hooks ($hooks | upsert pre_execution $pre_execution)
    )

    PROMPT_COMMAND_RIGHT: {||
        (
            # The initial value of `$env.CMD_DURATION_MS` is always `0823`, which is an official setting.
            # See https://github.com/nushell/nushell/discussions/6402#discussioncomment-3466687.
            let cmd_duration = if $env.CMD_DURATION_MS == "0823" { 0 } else { $env.CMD_DURATION_MS };
            let state_file = ([($nu.temp-path? | default '/tmp'), $'starship-redraw-($env.STARSHIP_SESSION_KEY)'] | path join);
            let state = try { open $state_file | str trim } catch { "" };
            # Reuse the left prompt's redraw count when it already recorded this draw.
            let redraw_count = if ($state | str starts-with "drawn ") {
                $state | split row " " | get 1 | into int
            } else if $state == "ran" {
                1
            } else {
                2
            };
            ^::STARSHIP:: prompt
                --right
                --cmd-duration $cmd_duration
                --redraw-count $redraw_count
                $"--status=($env.LAST_EXIT_CODE)"
                --terminal-width (term size).columns
                ...(
                    if (which "job list" | where type == built-in | is-not-empty) {
                        ["--jobs", (job list | length)]
                    } else {
                        []
                    }
                )
        )
    }
}
$env.STARSHIP_PRE_EXECUTION_HOOK_PID = ($nu.pid | into string)
# Nushell before 0.106 stores overlay hook updates in $env.config
# without activating them until config is reassigned.
$env.config = $env.config
}
