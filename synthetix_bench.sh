CONFIG_PATH="/etc/watagit.txt"

ROOT=$(cat "$CONFIG_PATH")
echo " root => $ROOT"

TEST_REPO_NAME="x.git"
TEST_REPO_PATH="$ROOT/$TEST_REPO_NAME"
WORK_DIR="/tmp/x" 
sudo rm -rf $ROOT/$TEST_REPO_NAME
sudo rm -rf $WORK_DIR
mkdir -p "$WORK_DIR"  
sudo chown root:archbtw $WORK_DIR # so user can access the `$WORK_DIR`
sudo chmod 770 $WORK_DIR
sudo -u gitusr git init --bare "$TEST_REPO_PATH"
sudo -u gitusr git -C "$TEST_REPO_PATH" symbolic-ref HEAD refs/heads/main

cd "$WORK_DIR"
git clone gitusr@localhost:/srv/git/$TEST_REPO_NAME
git remote add origin gitusr@localhost:/srv/git/$TEST_REPO_NAME
cd x
echo "Initial commit for benchmarking" > README.md
git add .
git commit -m "init"
git push origin main

for i in {1..100}; do
    for f in {1..3}; do # 3 files per commit 
        filename="src/${f}_${i}.txt"
        mkdir -p "$(dirname $filename)" # owner is `root`
        
        seq 1 500 | awk '{print "Line " NR ": RandomData_" int(rand()*99999) "_Batch'"$i"'"}' > "$filename"
    done
    
    git add .
    git commit -m "update batch $i"
done

git push origin main