#!/bin/bash
# this was handwritten by and single dev , no ai was used to write this script :3
# people tends to assume script = ai , but check my commits u will know

set -e 

if [ -t 1 ]; then
    R=$'\033[31m'   
    N=$'\033[0m'
    Y=$'\033[33m'   
    G=$'\033[32m'  
    O=$'\033[38;5;208m'
    P=$'\033[38;5;205m'
    C=$'\033[36m'
else
    R=''
    N=''
    Y=''   
    G=''
    C=''
    P=''
    O=''
fi

pre_ops() {
    INIT=$(ps -p 1 -o comm=)
    x=0
    package="git openssh"

    get_dis() {

    E=$(sudo cat /etc/os-release | grep ^ID= )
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
        echo "${R}> $distro with $INIT isnt a environment i support ,${N}${C} so can u plz download ssh and git${N}${P} :3${N} "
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
        echo "${R}>> fatal err encountered T~T${N}"
    fi

    }


set +e 

    command -v sshd &> /dev/null 

    s=$?
    
    command -v git &> /dev/null
    

    S=$?

set -e
    if [[ "$s" == "0" && $S == "0" ]]; then 
        echo ""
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

    command -v sshd &> /dev/null 

    C=$?
    
    command -v git &> /dev/null
    

    c=$?

    set -e 
    if [[ "$c" == "0" && "$C" == "0" ]]; then 
        echo ""
    else
        echo "${R}Cant install required files :<${N}"
    fi
}

pre_ops

ROOT="/srv/git"
TAR_INS_DIR="/opt/bin"
TMP_DIR="/tmp/watagit"
SCRIPT_PATH="$ROOT/hooks/post-receive"
CONF="Y"
CONFIG_PATH=/etc/watagit.txt
SSH_DIR="/home/${GIT_USER}/.ssh"
DEF_GIT_USER="${GIT_USER:-gitusr}"

echo "${C}>>>> Starin installation${N}${P} :3 ${N}"

echo "${C}> Checkin for git users ${N}"

if ! id "$GIT_USER" &>/dev/null; then
    GIT_USER=$DEF_GIT_USER
    echo "${C} >> No git user found , creatin one for ya${N}${P} :3 ${N}"
    # i had decided i wd not add any comments , but one of my frnd wasnt able to understand this portion so i will add comment 
    # so i basically make errs not exit , take the err code , use if blocks , if err then else and if code 0 then pritn created git usr
    set +e
    sudo useradd -d /var/lib/$GIT_USER -m -s /usr/bin/git-shell "$GIT_USER"
    status=$?
    set -e
    if ! [ $status -ne 0 ]; then
        echo "${G}> Created git user${N}${P} _< ${N}"
    else    
        sudo usermod -d /var/lib/$GIT_USER -s /usr/bin/git-shell -c "git" "$GIT_USER"
        echo "${Y}made the current $GIT_USER git-shell${N}"
        sudo mkdir -p /var/lib/$GIT_USER
    fi

else 
    echo "${C}>> Git user ${GIT_USER} already exists${N}${P} nya${N}"
    echo "${Y}>> Reusin $GIT_USER's home ${N}"
fi

GIT_HOME=$(sudo getent passwd $GIT_USER | cut -d: -f6)
SSH_DIR="$GIT_HOME/.ssh"

if [ -d "$GIT_HOME" ]; then
    echo "${C}> found home at $GIT_HOME${N}"
else 
    echo "${R}> encountered fatal err T~T${N}"
    exit 1
fi

curl -Lf "https://github.com/xore2/watagit/releases/download/1.7x/install.sh" -o "$TMP_DIR"

echo "${G}> package installed to $TMP_DIR${N}"

read -p ">${O} Shld i install it to $TAR_INS_DIR ?${N}${Y} [Y/N] ${N}:" CONFIRM

if [[ "$CONFIRM" =~ ^[Nn]$ ]]; then
    read -p ">${O} So where shld i download it? Tell me ${N}:" TAR_INS_DIR
fi    

if [ -d "$TAR_INS_DIR" ]; then
    echo "${G}found $TAR_INS_DIR${N}"
    sudo mv /tmp/watagit $TAR_INS_DIR/watagit
else
    echo ">${C} Bruh its an empty dir q: ${N}"
    sleep 0.7
    echo "${C}> but worry not i gotchu ^~^ ${N}"
    read -p "${O}Shld i make the dir => {$TAR_INS_DIR}? ${N}:" CONF
fi

if [[ "$CONF" =~ ^[Yy]$ ]]; then
    sudo mkdir -p "$TAR_INS_DIR"
else
    echo "${R} > Exiting :c ${N}"
    exit 0;
fi

echo "${C}ROOT is the path where everythin will be stored${N}"
read -p "${O}So can i put ROOT on $ROOT ?${N}${C} [Y/N]${N}" RX

if [[ "$RX" =~ ^[Yy]$ ]]; then
    echo ""
else
    read -p "${O}So where shld i put it?${N} :" ROOT
fi

echo "${G}Okkk so ROOT is $ROOT :>${N}"

sudo mkdir -p $ROOT
sudo chown -R $GIT_USER:$GIT_USER ${ROOT}

SCRIPT="
#!/bin/sh
TAR_INS_DIR=${TAR_INS_DIR}
ROOT=${ROOT}
(
  exec 9>${ROOT}/.watagit.lock
  flock -n 9 || exit 0
  ${TAR_INS_DIR}/watagit >>${ROOT}/watagit.log 2>&1
) &
exit 0
"

sudo chmod +x "${TAR_INS_DIR}/watagit"
sudo mkdir -p ${ROOT}/json 
sudo mkdir -p ${ROOT}/templates
echo ">${C} Installin hooks ${N}${P} _< ${N}"
sudo install -d -o "$GIT_USER" -g "$GIT_USER" "$ROOT" "$ROOT/json" "$ROOT/repo"
sudo install -d "$ROOT/hooks"

echo "${C}Installin hooks to $SCRIPT_PATH${N}${P} _<${N}"

printf '%s\n' "$SCRIPT" | sudo tee "$SCRIPT_PATH" >/dev/null
sudo chmod 0755 "$SCRIPT_PATH"
sudo chown "$GIT_USER:$GIT_USER" "$SCRIPT_PATH"

sudo install -o "$GIT_USER" -g "$GIT_USER" -m 0644 /dev/null "$ROOT/.watagit.lock"
sudo tee "$ROOT/templates/config" >/dev/null <<EOF
[core]
    hooksPath = ${ROOT}/hooks
EOF
echo ">> ${R}Warning!!! , it will change systemwide git settings ${N} "
sudo git config --system init.templateDir "$ROOT/templates"

echo "${C}Installin config on $CONFIG_PATH${N} ${P}_<${N}"

sudo touch $CONFIG_PATHinit.templateDir
echo $ROOT | sudo tee $CONFIG_PATH >& /dev/null
sudo chown -h $GIT_USER $CONFIG_PATH
sudo chmod 644 $CONFIG_PATH

echo "${C}Ok so now we will do ssh${N} ${P}:3${N}"

AUTH_PWD=$GIT_HOME/.ssh
sudo mkdir -p $AUTH_PWD
sudo chown -hR $GIT_USER $GIT_HOME
AUTH_KEY="$AUTH_PWD"/authorized_keys
sudo -u $GIT_USER touch $AUTH_KEY
echo "${R}gimme ur pub key here${N}${P} |${N}"
echo "                      ${P}v${N}"
read -sp "Public ssh key      :" PUB_KEY

echo $PUB_KEY | sudo -u $GIT_USER tee $AUTH_KEY &> /dev/null
sudo chmod -R 700 $AUTH_PWD

for r in ${ROOT}/*.git; do
    [ -d "$r" ] || continue
    [ -f "$r/HEAD" ] || continue
    sudo -u $GIT_USER git -C "$r" config core.hooksPath ${ROOT}/hooks
done

echo ">${Y} use ${N}${C}\"watagit clone {repo_url}\"${N}${Y} to add a repo frm a external source${N}${P} :3${N} "

echo ">${O} Reminder: ${N} ${C} use it on server ${N}"
# sudo -u "$GIT_USER" "$TAR_INS_DIR/watagit"

echo ">${G} Donnneeee youre good to go${N}${P}:3 ${N}"