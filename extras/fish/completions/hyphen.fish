function __hyphen_effects
    command hyphen list 2>/dev/null | string replace -ra '\e\[[0-9;]*m' '' | string trim | string replace -r '\s+' \t
end
function __hyphen_themes
    command hyphen themes 2>/dev/null | string replace -ra '\e\[[0-9;]*m' '' | string trim | string match -r '^\S+'
end
complete -c hyphen -f
complete -c hyphen -n __fish_use_subcommand -a '(__hyphen_effects)'
complete -c hyphen -n __fish_use_subcommand -a 'cycle random info list themes config'
complete -c hyphen -s t -l theme -x -a '(__hyphen_themes)' -d 'color theme'
complete -c hyphen -s f -l fps -x -d 'frames per second'
complete -c hyphen -s s -l speed -x -d 'speed multiplier'
complete -c hyphen -s o -l opt -x -d 'effect option key=value'
complete -c hyphen -s e -l every -x -d 'seconds per effect (cycle)'
complete -c hyphen -s a -l any-key -d 'any key quits'
complete -c hyphen -s T -l transparent -d 'use the terminal background'
complete -c hyphen -s l -l live -d 'animated info'
