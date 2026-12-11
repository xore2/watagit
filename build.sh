#!/bin/bash
set -e 

ROOT="/srv/git"
TAR_INS_DIR="/usr/local/bin"
TMP_DIR="/tmp/watagit"

echo ">>>> Starin installation :3"
curl -L "https://github.com/xore2/watagit/releases/download/v1/watagit" -o "$TMP_DIR"

echo "> package installed to $TMP_DIR "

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
sudo mkdir $ROOT/json 
sudo install -d ${TAR_INS_DIR}/templates
sudo echo -e "[core] \n hooksPath = ${TAR_INS_DIR}/hooks" > /srv/git/templates/config  
sudo watagit -u
echo "> Donnneeee youre good to go"