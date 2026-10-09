function __hy_effects
    command hyphen list 2>/dev/null | string replace -ra '\e\[[0-9;]*m' '' | string trim | string replace -r '\s+' \t
end
function __hy_themes
    command hyphen themes 2>/dev/null | string replace -ra '\e\[[0-9;]*m' '' | string trim | string match -r '^\S+'
end
complete -c hy -f
complete -c hy -n __fish_use_subcommand -a '(__hy_effects)'
complete -c hy -n __fish_use_subcommand -a 'cycle random info list themes config'
complete -c hy -s t -l theme -x -a '(__hy_themes)' -d 'color theme'
complete -c hy -s f -l fps -x -d 'frames per second'
complete -c hy -s s -l speed -x -d 'speed multiplier'
complete -c hy -s o -l opt -x -d 'effect option key=value'
complete -c hy -s e -l every -x -d 'seconds per effect (cycle)'
complete -c hy -s a -l any-key -d 'any key quits'
complete -c hy -s T -l transparent -d 'use the terminal background'
complete -c hy -s l -l live -d 'animated info'
