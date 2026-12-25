# watagit

Watagit is a small semi automatic self hosting git platform made with rust , shell and a bit of messy vite frontend , it helps you hosting ur repos locally or accesible  with a clouldflare tunnel :3

# Why did i make it ?

Well github didnt have much of any problems , but it is owned by microslop(a.k.a: microsoft or smth forgot the name ) and it doesnt sit right with me , so i thought i will js go ahead and make my own , bec it sounds cool .

# Features 

- No runtime dependencies (static json)
- No daemons , uses gits post-receive 
- auto detects arch, debian, fedora, alpine, artix (runit/openRC).
- read only json file , no risk of permission leaks 

--- 

# Installation

```bash
curl -LO https://github.com/xore2/watagit/releases/download/1.7x/install.sh

chmod +x install.sh

./install.sh

```
so this will ask for root passwd , and its required to run the script :3

also u need to put a ssh public key when the prompt asks for like this  -> 

![pub_key](assets/prmpt.png)

ok so to make a ssh key you wil have to run the followin commands in your  main pc 

```bash
ssh-keygen -t ed25519 -C "your_email@gamil.com_or_smth"
```

if u already have an ssh key , u can use tht :3  

```bash
cat /home/$USER/.ssh/ed25519*pub  
# works only if u have one public key 
```
and cp-paste the output to the ssh prompt and ure good to go 

---

# What it does ?

Basically it turns ur repos in json , no api no db literally nothin 

When someone pushes code , it fires the git hooks , and the server runs `watagit` which reads the git db and serializes into json , and a frontend for eyes :3 .

---

### Post installation usage

Once installed, add repos using the binary:

```bash
# ssh to server with a diff user to run these
sudo -u gitusr /opt/bin/watagit clone https://github.com/user/repo.git

# force update JSONs 
sudo -u gitusr /opt/bin/watagit
```

and frm ur machine(not the server)

```bash
git clone gitusr@<ip or localhost>:/path/to/reponame.git 
```
and then normal git ops :3 

# Workflow 

So watagit has 3 parts ->

- Rust bninary (handwritten)
- install (handwritten)
- web (optional , ai assisted )

### so the rust binary has 2 functions ->

1. path/to/watagit  [default is /opt/bin]

   ^^^^^^^^^^^^^^^

> this one upgrades the json files containing the info abt the commits and the files 

2. path/to/watagit clone <link.to.external.git>

     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

> this one clones the repo to the root dir (tht one u choose during install) with hooks installed and .git only 

### the install.sh one ->

well it's a bash script tht automates the whole process of installation , hook injection , dir creation , git user creation etc , heres a bash -x output to explain the workflow ->

[logs](logs.txt)

so at first the install.sh checks for if git and ssh is installed or not -> 

```mermaid
flowchart TD
    A["are git and ssh already installed?<br/>(checked via `command -v`) "]
    
    A -- Yes --> B["skips distro & init system "]
    B --> E["starts the installation"]
    
    A -- No --> C["detect init system via `PID 1`"]
    C --> D["distro via `/etc/os-release`"]
    D --> E
```
---


#### Installation workflow 

```mermaid
flowchart TD
    A["$GITUSER already exist?"]
    
    A -- Yes --> B["switch its shell to /usr/bin/git-shell<br/> with usermod"]
    A -- No --> C["create the user with<br/>/usr/bin/git-shell with useradd"]
    
    B --> D["set up the user's home directory"]
    C --> D

    D --> E["installs the watagit binary to $PATH(chosen by usr)"] --> F["User choses $ROOT "]
    F --> G[puts the hook script and makes required dirs in $ROOT] --> H["change owener of $ROOT and binary to $GITUSER and set up right permissions"] --> I["install hooks to $SCRIPT_PATH and adds tht to init.templateDir "] 

    I --> J["Asks for pub ssh "] --> K["Put the ssh into /home/of/$GITUSER/.ssh/authorized_keys"]
    K --> L[Done]

```

### Web 

shows the repname/reponame.json and index.json frm $ROOT dir

![web](assets/allworks.png)

**i have made a live web version of it =>**

---
[LINK](https://staleness-emphasis-surviving.ngrok-free.dev/)
---

it runs on hackclub's nest , a cloud hosting platform (bec my home server is more unstable than Unbinilium) , i used the `./services/systemd/*` files as for services 

---

# Benchmark

##  Pc specs  =>  

> CPU: `AMD Ryzen Embedded R1505G (4) @ 3.30 GHz`

> RAM: `16gb ddr4 3200mhz cl22`

> Ssd: `Gen 4 nvme (though the cpu caps it at gen 3)`


### Result of synthetic scripts benchmark 


it took 0.192 seconds to serialize the `500 lines` diff each file and `3 file` each commit , `100 commits` 

![](assets/yay.png)

###  Results of runnig watagit over tokio-rs

fetched the repo frm here =>

[](https://github.com/tokio-rs/tokio)

![](assets/tokio.png)

it took 0.297 seconds to serialize the `4965 commits` , diff size not verified 

###  Results of runnig watagit over Watagit 

fetched the repo frm here =>

![](assets/wata.png)

it took 0.079 secs to serialize `115 commits ` and morderate size 
(well i added this as a standard small repo)

---

# How to use it ?

1. Make sure u have .git in serverside (if new then `git init --bare` or clone with binary)
2. make sure u added ur dev machines pub key during installation 
3. clone the repo frm server (use `watagit binary`) 
4. Add the server ssh url to git repo with `git remote add origin https://ssh@server.xyz:/srv/git/reponame.git(ur server link here)`
4. make same changes and use git as usual 
5. push and it will auto update the `$ROOT/json/reponame.json` and the `$ROOT/index.json` too
6. Actually it fires the git hook script on push which contains the watagit binart 
 

# License 

The MIT License (MIT) © 2026 

> Well use it , distribute it idc , give it a star if possible :3
