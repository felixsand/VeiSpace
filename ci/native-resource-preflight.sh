# Source from native CI entry points so the limit applies to their children.
# 4096 is the qualified development target, not a production minimum.
veispace_fd_limit=$(ulimit -Sn)
if [[ "$veispace_fd_limit" != unlimited ]] && (( veispace_fd_limit < 4096 )); then
    if ! ulimit -Sn 4096; then
        echo 'VeiSpace CI: cannot raise soft file descriptor limit to 4096; check ulimit -Hn and runner configuration.' >&2
        exit 1
    fi
fi
unset veispace_fd_limit
