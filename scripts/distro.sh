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

if [ "$distro" == "ubuntu" ]; then
    pacman="apt"
elif [ "$distro" == "arch" ]; then 
    pacman="pacman"
    package="git openssh"
elif [ "$distro" == "fedora" ]; then 
    pacman="dnf"
elif [ "$distro" == "nobara" ]; then
    pacman="dnf"
elif [ "$distro" == "pop" ]; then
    pacman="apt"
elif [ "$distro" == "debian" ]; then
    pacman="apt"
elif [ "$distro" == "artix" ]; then
    pacman="pacman"
    if [ $INIT == "runit" ]; then 
        package="git openssh openssh-runit"
    elif [ $INIT == "openrc-init" ]; then
    package="git openssh openssh-openrc"
    fi
elif [ "$distro" == "linuxmint" ]; then
    pacman="apt"
elif [ "$distro" == "rocky" ]; then
    pacman="dnf"
elif [ "$distro" == "alpine" ]; then
    pacman="apk"
elif [ "$distro" == "artix" ]; then
    pacman="pacman"
else 
    echo "> Not among the popular distros , i i will add err handlin for it later "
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
    echo "sucess :3"
else 
    x=1
    get_dis
    $install 
 
fi

if [[ $INIT == "systemd" && $x == 1 ]]; then # systemd is in small 
        sudo systemctl enable sshd || sudo systemctl enable ssh # need proper div for all distros
elif [[ $INIT == "runit" && $x == 1 ]]; then 
        sudo ln -s /etc/runit/sv/sshd /run/runit/service/
elif [[ $INIT == "oppenrc-init" && $x == 1 ]]; then 
        sudo rc-update add sshd default
        sudo rc-service sshd start
fi
