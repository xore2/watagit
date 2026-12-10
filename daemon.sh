#!/bin/bash
set -e

WATCH_DIR="/srv/git"
STATE_FILE="/tmp/watagit_state.txt"
BINARY="watagit"

echo "> Starin watcher :3"

if [ ! -f "$STATE_FILE" ]; then
    echo "> first run, generating state file ..."
    ls "$WATCH_DIR" > "$STATE_FILE"
fi

while true; do
    CURRENT_LIST=$(ls "$WATCH_DIR")
    
    if ! cmp -s <(echo "$CURRENT_LIST") "$STATE_FILE"; then
        echo "> change detected"
        
        NEW_REPOS=$(comm -13 <(sort "$STATE_FILE") <(echo "$CURRENT_LIST" | sort))
        
        if [ -n "$NEW_REPOS" ]; then
            echo "$NEW_REPOS" | while read -r REPO_NAME; do
                if [ -d "$WATCH_DIR/$REPO_NAME/.git" ]; then
                    echo "> Updating $REPO_NAME"
                    $BINARY update "$REPO_NAME"
                    
                    HOOK_PATH="$WATCH_DIR/$REPO_NAME/.git/hooks/post-receive"
                    mkdir -p "$(dirname "$HOOK_PATH")"
                    cat <<EOF > "$HOOK_PATH"


$BINARY update "\$(basename \$(pwd))" >> /var/log/watagit-hook.log 2>&1
EOF
                    chmod +x "$HOOK_PATH"
                fi
            done
            
            echo "$CURRENT_LIST" > "$STATE_FILE"
        else
            echo "> Repos removed. Updating state."
            echo "$CURRENT_LIST" > "$STATE_FILE"
        fi
    fi
    
    sleep 10
done