r=$1; c=$2; n=${r##*/}; d=/tmp/work/duel3/orig/$n; [ -f $d/.done ] && exit; mkdir -p $d
curl -sfL --retry 3 "https://codeload.github.com/$r/tar.gz/$c" | tar xz -C $d --strip-components 1 2>/dev/null; [ ${pipestatus[1]} -eq 0 ] && touch $d/.done || echo "failed $r"
