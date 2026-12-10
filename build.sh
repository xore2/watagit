#!/bin/bash
set -e 

ROOT="/srv/git"
TAR_INS_DIR="/usr/local/bin"

echo "Starin installation :3"
curl -L "https://github.com/xore2/watagit/releases/download/v1/watagit" -o "/tmp/watagit"
echo "package installed "
read -p "Shld i install it to  ?" CONFIRM

if [[ "$CONFIRM" =~ ^[Yy]$ ]]; then
    echo "Yez sir"

else
    read "So where shld i install it? " TAR_INS_DIR
fi

sudo mv /tmp/watagit $TAR_INS_DIR/watagit



