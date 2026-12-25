# batch.sh <name> <jobs.json> <timeout>
cd "$(dirname "$0")"; mkdir -p b/$1/out; cp $2 b/$1/JOBS.json; cp RUN.md b/$1/; cd b/$1
timeout ${3:-1500} codex exec --skip-git-repo-check -s workspace-write -c sandbox_workspace_write.network_access=true -c model_reasoning_effort='"low"' -C . "Read RUN.md and do exactly that." < /dev/null > log.txt 2>&1
echo "$1: $(find out -name '*.wav' | wc -l)/$(python -c "import json;print(len(json.load(open('JOBS.json'))))") $(tail -1 log.txt | cut -c1-300)"
