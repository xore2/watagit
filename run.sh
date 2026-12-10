mkdir -p /home/$USER/.watagit
PATH_LCK=/home/$USER/.watagit/watagit.lck
if [-f "$PATH_LCK"]; then
    echo "_"
else
    echo "$PATH_LCK doesnt exist , creating for u :3 "
    touch $PATH_LCK 
fi
STATE=$(cat $PATH_LCK)

if [ "$STATE" == "0" ]; then
    echo "1" > "$PATH_LCK"
    STATE=$(cat $PATH_LCK)
    echo "> ok pass"
else
    echo "> watagit is already runnin"
    exit 0
fi
