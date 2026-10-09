function hy --description 'hyphen: terminal eye candy (tab = menu, n/b = switch)'
    set -l bin (command -s hyphen)
    test -x "$bin"; or set bin $HOME/.local/bin/hyphen
    if not test -x "$bin"
        echo "hy: hyphen not found, build it: cargo build --release in the hyphen repo" >&2
        return 127
    end
    $bin $argv
end
