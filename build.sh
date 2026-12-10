#!/bin/bash
set -e 

ROOT="/srv/git"
TAR_INS_DIR="/usr/local/bin"
TMP_DIR="/tmp/watagit"
X=1

echo "> Starin installation :3"
curl -L "https://github.com/xore2/watagit/releases/download/v1/watagit" -o "$TMP_DIR"

echo "> package installed to $TMP_DIR "

read -p "> Shld i install it to $TAR_INS_DIR ? :" CONFIRM

if [[ "$CONFIRM" =~ ^[Nn]$ ]]; then
    read -p "> So where shld i download it? Tell me :" TAR_INS_DIR
    X=$(X-1)
fi    

echo "$X"
if [ -z "$TAR_INS_DIR" ]; then
    echo "> Bruh its an empty dir q: "
    echo "> but worry not i gotchu ^~^"
    read -p "Shld i make the dir $TAR_INS_DIR? :" CONF
    if [[ "$CONF" =~ ^[Yy]$ ]]; then
        sudo mkdir -p "$TAR_INS_DIR"
    else
        echo "> Exiting :c"
        exit 0;
    fi
fi


#sudo mv /tmp/watagit $TAR_INS_DIR/watagit
#sudo chmod +x "${TAR_INS_DIR}/watagit"
#echo "> Donnneeee youre good to go"