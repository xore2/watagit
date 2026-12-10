mkdir -p /home/$USER/.watagit
PATH_LCK=/home/$USER/.watagit/watagit.lck
if [ -f "$PATH_LCK" ]; then
    echo "LOCK file at $PATH_LCK exists u needa delete that to use git "
else
    echo "ok pass"
fi
