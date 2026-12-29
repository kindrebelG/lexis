import sys;sys.path.insert(0,'code')
from ctx import *
import subprocess
exe=sys.argv[1]
def go(n):
    b,r,F,U,G,T,D=load(n)
    if len(set(T.values()))<2:return None
    j=json.loads(subprocess.run([exe,'audit',f'{b}/{r}','--json'],capture_output=True,text=True).stdout)
    s=[ari({f:i for i,g in enumerate(j[k]) for f in g['files']},T,True) for k in('contexts','areas')]
    return b,r,*s,len(j['areas'])
def main():
    with ProcessPoolExecutor(4) as ex:X=[x for x in ex.map(go,sorted(os.listdir('mat'))) if x]
    m=lambda v:sum(v)/len(v)
    for b in list(R)+['']:
        Y=[x for x in X if x[0]==b or not b];print(b or 'all',len(Y),'contexts %.3f areas %.3f better %.3f'%(m([x[2] for x in Y]),m([x[3] for x in Y]),m([max(x[2],x[3]) for x in Y])))
if __name__=='__main__':main()
