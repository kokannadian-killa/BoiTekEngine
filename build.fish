#!/usr/bin/env fish
set -x RUST_LOG info
set PROJ_PATH /home/ko-terminal/Projects/BIOTEKENGINE_v1/start\ me/BIOTEKENGINE_v1/

echo ">>> BIOTEKENGINE UNIFIED BUILD SEQUENCE <<<"
echo "Project: $PROJ_PATH"

if not test -d $PROJ_PATH
    mkdir -p $PROJ_PATH
    echo "Created project directory"
end

cd $PROJ_PATH

echo ">>> Fetching dependencies..."
cargo fetch

echo ">>> Building release binary..."
cargo build --release

if test $status -eq 0
    echo ">>> BUILD SUCCESS <<<"
    echo "Binary: $PROJ_PATH/target/release/biotekengine"
    echo ""
    echo "Initialize with authorized scope:"
    echo "  ./target/release/biotekengine init ./config/scope.txt"
    echo "Enter dream state:"
    echo "  ./target/release/biotekengine dream"
    echo "Deploy swarm:"
    echo "  ./target/release/biotekengine swarm <target>"
    echo ""
    echo "Ensure Ollama is serving your Dolphin GGUF:"
    echo "  ollama run dolphin3.0-llama3.2-3b"
else
    echo ">>> BUILD FAILED <<<"
    echo "Check errors above."
end
