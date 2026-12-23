CONFIG_PATH="/etc/watagit.txt"

ROOT=$(cat "$CONFIG_PATH")
echo " root => $ROOT"

TEST_REPO_NAME="synthetic_bench.git"
TEST_REPO_PATH="$ROOT/$TEST_REPO_NAME"

sudo -u gitusr git init --bare "$TEST_REPO_PATH"

