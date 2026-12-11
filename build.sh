#!/bin/bash
set -e 

ROOT="/srv/git"
TAR_INS_DIR="/opt/bin"
TMP_DIR="/tmp/watagit"
GIT_USER="${GIT_USER:-git}"
SCRIPT="
#!/bin/sh
(
  exec 9>${ROOT}/.watagit.lock
  flock -n 9 || exit 0
  ${TAR_INS_DIR}/watagit -u >>${ROOT}/watagit.log 2>&1
) &
exit 0
"
SCRIPT_PATH="$ROOT/hooks/post-receive"
echo ">>>> Starin installation :3"
curl -L "https://github.com/xore2/watagit/releases/download/v1/watagit" -o "$TMP_DIR"

echo "> package installed to $TMP_DIR "
sudo mkdir $TAR_INS_DIR
read -p "> Shld i install it to $TAR_INS_DIR ? :" CONFIRM

if [[ "$CONFIRM" =~ ^[Nn]$ ]]; then
    read -p "> So where shld i download it? Tell me :" TAR_INS_DIR
fi    

if [ -d "$TAR_INS_DIR" ]; then
    echo "found $TAR_INS_DIR"
    sudo mv /tmp/watagit $TAR_INS_DIR/watagit
else
    echo "> Bruh its an empty dir q: "
    sleep 0.7
    echo "> but worry not i gotchu ^~^"
    read -p "Shld i make the dir => {$TAR_INS_DIR}? :" CONF
    if [[ "$CONF" =~ ^[Yy]$ ]]; then
        sudo mkdir -p "$TAR_INS_DIR"
    else
        echo "> Exiting :c"
        exit 0;
    fi
fi

sudo chmod +x "${TAR_INS_DIR}/watagit"
sudo mkdir ${ROOT}/json 
sudo mkdir ${ROOT}/templates
echo "> Installin hooks _<"
sudo install -d -o "$GIT_USER" -g "$GIT_USER" "$ROOT" "$ROOT/json" "$ROOT/repo"
sudo install -d "$ROOT/hooks"
read -p "shld i write $SCRIPT to $SCRIPT_PATH [Y/N]:" GG
if [[ "$GG" =~ ^[Nn]$ ]]; then
    exit 0
else
sudo tee "$SCRIPT_PATH" >/dev/null <<EOF
$SCRIPT
EOF
fi

sudo chmod 0755 "$ROOT/hooks/post-receive"
sudo chown "$GIT_USER:$GIT_USER" "$ROOT/hooks/post-receive"
sudo install -o "$GIT_USER" -g "$GIT_USER" -m 0644 /dev/null "$ROOT/.watagit.lock"
sudo tee "$ROOT/templates/config" >/dev/null <<'EOF'
[core]
    hooksPath = /srv/git/hooks
EOF

sudo git config --system init.templateDir "$ROOT/templates"

for r in "$ROOT"/*.git; do
    [ -d "$r" ] || continue
    sudo -u "$GIT_USER" git -C "$r" config core.hooksPath "$ROOT/hooks"
done

sudo -u $GIT_USER watagit -u

echo "> Donnneeee youre good to go"