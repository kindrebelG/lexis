#!/bin/sh
# run.sh LEXIS OUTDIR: plant in every dev repo
mkdir -p $2; cd "$(dirname $0)/.."
ls dev | xargs -P5 -I{} sh -c 'python3 -I code/plant.py $1 dev $2/$3.tsv $3 > $2/$3.log 2>&1' _ $1 $2 {}
python3 - $2 <<'P'
import glob,collections,sys
T=collections.defaultdict(lambda:collections.defaultdict(collections.Counter))
for f in sorted(glob.glob(sys.argv[1]+'/*.tsv')):
  for l in open(f).read().split('\n')[1:]:
    if l:r=l.split('\t');T[r[1]][r[0]][r[3]]+=1
for k,v in T.items():
  print(k,dict(sum((c for c in v.values()),collections.Counter())),{r[:14]:f"{c['found']}/{c['found']+c['missed']}" if k!='harmless' else dict(c) for r,c in v.items()})
P
