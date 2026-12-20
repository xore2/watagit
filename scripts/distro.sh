#!/bin/bash

# well dont use it stand alone 
set -e

INIT=$(ps -p 1 -o comm=)
x=0
package="git openssh"

get_dis() {

E=$(sudo cat /etc/os-release | grep ^ID )
distro=$(echo ${E#ID=})
echo $distro

if [[ "$distro" == "ubuntu" || "$distro" == "pop" || "$distro" == "debian" || "$distro" == "linuxmint"  ]]; then
    pacman="apt"
elif [ "$distro" == "arch" ]; then 
    pacman="pacman"
    package="git openssh"
elif [[ "$distro" == "fedora" || "$distro" == "rocky" ]]; then 
    pacman="dnf"
elif [ "$distro" == "artix" ]; then
    pacman="pacman"
    if [ $INIT == "runit" ]; then 
        package="git openssh openssh-runit"
    elif [ $INIT == "openrc-init" ]; then
    package="git openssh openssh-openrc"
    else 
    echo "$distro with $INIT isnt a environment i support , so can u plz download ssh and git :3 "
        return 1
    fi
elif [ "$distro" == "alpine" ]; then
    pacman="apk"
elif [ "$distro" == "artix" ]; then
    pacman="pacman"
else 
    echo "> $distro with $INIT isnt a environment i support , so can u plz download ssh and git :3 "
    return 1
fi

if [ "$pacman" == "apt" ]; then
    package="git openssh-server"
    install="sudo $pacman install -y $package"
elif [ "$pacman" == "pacman" ]; then 
    install="sudo $pacman -S --noconfirm $package"
elif [ "$pacman" == "dnf" ]; then 
    package="git openssh-server"
    install="sudo $pacman install -y $package"
elif [ "$pacman" == "apk" ]; then 
    package="git openssh"
    install="sudo $pacman add $package"
else 
    echo ">> fatal err encountered T~T"
fi

}


set +e 

command -v sshd &> /dev/null && command -v git &> /dev/null

set -e 

s=$?
if [ "$s" == "0" ]; then 
    echo ":3"
else 
    x=1
    get_dis
    $install 
 
fi

if [[ $INIT == "systemd" && $x == 1 ]]; then # systemd is in small 
        sudo systemctl enable sshd || sudo systemctl enable ssh # need proper div for all distros
elif [[ $INIT == "runit" && $x == 1 ]]; then 
        sudo ln -sf /etc/sv/sshd /etc/runit/runsvdir/default/sshd
        sudo sv start sshd
elif [[ $INIT == "openrc-init" && $x == 1 ]]; then 
        sudo rc-update add sshd default
        sudo rc-service sshd start
fi

set +e 

command -v sshd &> /dev/null && command -v git &> /dev/null

set -e 

c=$?
if [ "$c" == "0" ]; then 
    echo "donnee"
else 
    echo "Cant install required files :<"
    return 1
fi
