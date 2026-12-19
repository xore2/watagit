# well dont use it stand alone 
set -e

INIT=$(ps -p 1 -o comm=)

echo "$INIT"
E=$(sudo cat /etc/os-release | grep ^ID )
distro=$(echo ${E#ID=})
echo $distro

set +e 
command -v sshd &> /dev/null
set -e 
s=$?
if [ "$s" == "0" ]; then 
    echo "sucess :3"
else 
    echo "fck u"
fi


if [ "$distro" == "ubuntu" ]; then
    pacman="apt"
elif [ "$distro" == "arch" ]; then 
    pacman="pacman"
elif [ "$distro" == "fedora"]; then 
    pacman="dnf"
elif [ "distro" == "nobara" ]; then
    pacman="dnf"
elif [ "distro" == "pop" ]; then
    pacman="apt"
elif [ "distro" == "debian" ]; then
    pacman="apt"
elif [ "distro" == "artix" ]; then
    pacman="pacman"
elif [ "distro" == "linuxmint" ]; then
    pacman="apt"
elif [ "distro" == "rocky" ]; then
    pacman="dnf"
elif [ "distro" == "alpine" ]; then
    pacman="apk"
elif [ "distro" == "artix" ]; then
    pacman="pacman"
else 
    echo "> Not among the popular distros , so  "
fi

echo "$pacman"