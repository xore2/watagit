#!/bin/bash
set -e 

if [ -t 1 ]; then
    R=$'\033[31m'   
    N=$'\033[0m'
    Y=$'\033[33m'   
    G=$'\033[32m'  
    O=$'\033[38;5;208m'
else
    R=''
    N=''
    Y=''   
    G=''  
fi

ROOT="/srv/git"
TAR_INS_DIR="/opt/bin"
TMP_DIR="/tmp/watagit"
GIT_USER="${GIT_USER:-git}"
SCRIPT_PATH="$ROOT/hooks/post-receive"
CONF="Y"
echo "${Y}>>>> Starin installation${N}${G} :3 ${N}"
sudo chown -R git:git /srv/git
curl -Lf "https://github.com/xore2/watagit/releases/download/v1/watagit" -o "$TMP_DIR"

echo "${G}> package installed to $TMP_DIR${N}"

read -p ">${O} Shld i install it to $TAR_INS_DIR ? [Y/N] ${N}:" CONFIRM

if [[ "$CONFIRM" =~ ^[Nn]$ ]]; then
    read -p "> So where shld i download it? Tell me :" TAR_INS_DIR
fi    

if [ -d "$TAR_INS_DIR" ]; then
    echo "found $TAR_INS_DIR"
    sudo mv /tmp/watagit $TAR_INS_DIR/watagit
else
    echo ">${Y} Bruh its an empty dir q: ${N}"
    sleep 0.7
    echo "${G}> but worry not i gotchu ^~^ ${N}"
    read -p "${O}Shld i make the dir => {$TAR_INS_DIR}? ${N}:" CONF
fi

if [[ "$CONF" =~ ^[Yy]$ ]]; then
    sudo mkdir -p "$TAR_INS_DIR"
else
    echo "${R} > Exiting :c ${N}"
    exit 0;
fi

SCRIPT="
#!/bin/sh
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
echo ">${Y} Installin hooks ${N}${G} _< ${N}"
sudo install -d -o "$GIT_USER" -g "$GIT_USER" "$ROOT" "$ROOT/json" "$ROOT/repo"
sudo install -d "$ROOT/hooks"

echo "Installin hooks to $SCRIPT_PATH _<"

printf '%s\n' "$SCRIPT" | sudo tee "$SCRIPT_PATH" >/dev/null
sudo chmod 0755 "$SCRIPT_PATH"
sudo chown "$GIT_USER:$GIT_USER" "$SCRIPT_PATH"

sudo install -o "$GIT_USER" -g "$GIT_USER" -m 0644 /dev/null "$ROOT/.watagit.lock"
sudo tee "$ROOT/templates/config" >/dev/null <<EOF
[core]
    hooksPath = ${ROOT}/hooks
EOF

echo ">> Warning!!! , it will change systemwide git settings  "
sudo git config --system init.templateDir "$ROOT/templates"

for r in /srv/git/*.git; do
    [ -d "$r" ] || continue
    [ -f "$r/HEAD" ] || continue
    sudo -u git git -C "$r" config core.hooksPath /srv/git/hooks
done

sudo -u "$GIT_USER" "$TAR_INS_DIR/watagit" -u

echo ">${G} Donnneeee youre good to go${N}${O}:3 ${N}"