CONFIG_PATH="/etc/watagit.txt"

ROOT=$(cat "$CONFIG_PATH")
echo " root => $ROOT"

TEST_REPO_NAME="synthetic_bench.git"
TEST_REPO_PATH="$ROOT/$TEST_REPO_NAME"
WORK_DIR="/tmp/heavy_work_$$" 
sudo rm -rf $ROOT/$TEST_REPO_NAME
mkdir -p "$WORK_DIR"
sudo -u gitusr git init --bare "$TEST_REPO_PATH"


cd "$WORK_DIR"
git init .
git remote add origin "file://$TEST_REPO_PATH"

echo "Initial commit for benchmarking" > README.md
git add .
git commit -m "init"
git push origin master

for i in {1..100}; do
    for f in {1..3}; do # 3 files per commit 
        filename="src/${f}_${i}.txt"
        mkdir -p "$(dirname $filename)"
        
        seq 1 500 | awk '{print "Line " NR ": RandomData_" int(rand()*99999) "_Batch'"$i"'"}' > "$filename"
    done
    
    git add .
    git commit -m "update batch $i"
done

sudo -u gitusr git push origin master

WATAGIT_BIN="/home/archbtw/watagit/target/release/watagit"

rm -rf "$WORK_DIR"