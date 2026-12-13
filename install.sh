#!/bin/bash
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

ROOT="/srv/git"
TAR_INS_DIR="/opt/bin"
TMP_DIR="/tmp/watagit"
GIT_USER="${GIT_USER:-git}"
SCRIPT_PATH="$ROOT/hooks/post-receive"
CONF="Y"
CONFIG_PATH=/etc/watagit.txt

echo "${C}>>>> Starin installation${N}${P} :3 ${N}"
curl -Lf "https://github.com/xore2/watagit/releases/download/v1.5/watagit" -o "$TMP_DIR"

echo "${G}> package installed to $TMP_DIR${N}"

echo "${C}Makin config at $CONFIG_PATH ${N}"
sudo touch $CONFIG_PATH
sudo chown root:"$GIT_USER" "$CONFIG_PATH"
sudo chmod 640 "$CONFIG_PATH"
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

echo "ROOT is the path where everythin will be stored"
read -p "So can i put ROOT on $ROOT ? [Y/N]" RX

if [[ "$RX" =~ ^[Yy]$ ]]; then
    echo ""
else
    read -p "So where shld i put it? :" ROOT
fi

echo "Okkk so ROOT is $ROOT :>"

sudo chown -R git:git ${ROOT}

echo "$ROOT" | sudo tee $CONFIG_PATH > /dev/null

SCRIPT="
#!/bin/sh
TAR_INS_DIR=${TAR_INS_DIR}
ROOT=${ROOT}
(
  exec 9>${ROOT}/.watagit.lock
  flock -n 9 || exit 0
  ${TAR_INS_DIR}/watagit -u >>${ROOT}/watagit.log 2>&1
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

for r in ${ROOT}*/.git; do
    [ -d "$r" ] || continue
    [ -f "$r/HEAD" ] || continue
    sudo -u git git -C "$r" config core.hooksPath ${ROOT}/hooks
done

sudo -u "$GIT_USER" "$TAR_INS_DIR/watagit" -u

echo ">${G} Donnneeee youre good to go${N}${P}:3 ${N}"