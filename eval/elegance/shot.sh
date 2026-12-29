# shot.sh DESIGN_JS REPO OUT_PNG [labels|bare] [dark|light]   env SIZE=1400,1000
E=/tmp/work/elegance
python3 -I $E/harness/build.py "$1" $E/data/$2.json "${3%.png}.html" ${4:-labels} ${5:-dark}
"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --user-data-dir=$(mktemp -d) --window-size=${SIZE:-1400,1000} --enable-logging=stderr --virtual-time-budget=8000 --screenshot="$3" "file://${3%.png}.html" 2>&1 | grep CONSOLE | cut -d' ' -f2- | cut -c1-400
