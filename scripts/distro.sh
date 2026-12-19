# well dont use it stand alone 
set -e

INIT=$(ps -p 1 -o comm=)

echo "$INIT"
package="git openssh"
get_dis() {

E=$(sudo cat /etc/os-release | grep ^ID )
distro=$(echo ${E#ID=})
echo $distro

if [ "$distro" == "ubuntu" ]; then
    pacman="apt"
elif [ "$distro" == "arch" ]; then 
    pacman="pacman"
elif [ "$distro" == "fedora"]; then 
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
        package="git-runit openssh-runit"
    elif [ $INIT == "oppenrc-init" ]; then
    package="git-openrc openssh-openrc"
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
    echo "> Not among the popular distros "
fi

if [ "$pacman" == "apt" ]; then
    package="git openssh-server"
    install="sudo $pacman install -y $package"
elif [ "$pacman" == "pacman" ]; then 
    package="git openssh"
    install="sudo $pacman -S --noconfirm $package"
elif [ "$pacman" == "dnf" ]; then 
    package="git openssh-server"
    install="sudo $pacman install -y $package"
elif [ "$pacman" == "apk" ]; then 
    package="git openssh"
    install="sudo $pacman add $package"
else 
    echo ">> "
fi

}

echo $install 


set +e 
command -v sshd &> /dev/null && command -v git &> /dev/nullset -e 
s=$?
if [ "$s" == "0" ]; then 
    get_dis
    echo "sucess :3"
else 
    echo "1" 
fi

if [ $INIT == "Systemd" ]; then
        $install 
        sudo systemctl enable sshd && sudo systemctl enable ssh
elif [ $INIT == "runit" ]; then 
        $install
        sudo ln -s /etc/runit/sv/sshd /run/runit/service/
elif [ $INIT == "oppenrc-init" ]; then 
        $install
        sudo rc-update add sshd default
        sudo rc-service sshd start
fi

echo "$pacman"