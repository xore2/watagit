# well dont use it stand alone 

INIT=$(ps -p 1 -o comm=)

echo "$INIT"
E=$(sudo cat /etc/os-release | grep ^ID )
distro=$(echo ${E#ID=})
echo $distro
