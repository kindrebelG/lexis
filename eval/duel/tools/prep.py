"""Two copies of each repository, five faults in each, under names nobody would look for. The key stays here."""
import sys,json,os,random,re,subprocess
ROUND=sys.argv[1] # duel, duel3, duel4, duel5: also the seed
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../field/tools'));import plant8 as P
for l,(h,b) in list(P.STORE.items()):
    for x,y in(('save{N}ToDatabase','archive{N}'),('delete{N}FromDatabase','purge{N}'),('save_{n}_to_database','archive_{n}'),('delete_{n}_from_database','purge_{n}'),('saveToDatabase','archive'),('SaveToDatabase','Archive'),('deleteFromDatabase','purge'),('DeleteFromDatabase','Purge'),('save_to_database','archive'),('delete_from_database','purge'),('{N}DatabaseExport','{N}Archive'),('databaseConnection','connection'),('database_connection','connection')):b=b.replace(x,y)
    P.STORE[l]=(h,b)
# Other libraries than the first time.
SWAP={} if ROUND=='duel' else {'java':[('java.sql.Connection;\nimport java.sql.DriverManager;\nimport org.postgresql.Driver','java.sql.Connection;\nimport java.sql.DriverManager'),('jdbc:postgresql','jdbc:mariadb')],
'cs':[('Npgsql','Microsoft.Data.SqlClient'),('using System.Data.SqlClient;\n','')],
'go':[],
'py':[('psycopg2','MySQLdb'),('"postgresql://db/app"','host="db"')],
'rb':[("require 'pg'\nrequire 'redis'","require 'redis'"),("PG.connect(dbname: 'app')","Redis.new(host: 'db')"),('connection.exec(sql)','connection.set("k", sql)')],
'ts':[("{{ Client as PostgresClient }} from 'pg'","{{ createClient }} from 'redis'"),("import Redis from 'ioredis';\n",''),("new PostgresClient('postgres://db/app')","createClient()"),("new Redis()","createClient()")],
'rs':[('use sqlx::postgres::PgPool;\n',''),('PgPool::connect("postgres://db/app").await.unwrap()','Client::open("redis://db").unwrap()'),('sqlx::query(sql).execute(&database_pool).await.unwrap()','database_pool.get_connection().unwrap().set("k", sql).unwrap()')],
'php':[]}
for l,xs in SWAP.items():
    h,b=P.STORE[l]
    for x,y in xs:
        assert x in h or x in b,(l,x);h,b=h.replace(x,y),b.replace(x,y)
    P.STORE[l]=(h,b.replace('redisClient','client').replace('redis_client','client').replace('sqlTable','table').replace('sql_table','table'))
_plant=P.plant
def plant(repo,kind,rng):
    got=_plant(repo,kind,rng)
    if got and SWAP and kind=='leak' and repo.files[got[2][0]][0]=='go':
        f=got[2][0];got[0][f]=got[0][f].replace('"github.com/jmoiron/sqlx"','"database/sql"').replace('_ "github.com/lib/pq"','_ "modernc.org/sqlite"').replace('sqlx.Open("postgres", "postgres://db/app")','sql.Open("sqlite", "app.db")')
    return got
P.plant=plant
key={}
for r in sorted(os.listdir('orig')):
    for v in(1,2):
        n=f'{r}-{v}';w='w/'+n
        if not os.path.exists(w):subprocess.run(['cp','-cR','orig/'+r,w],check=True)
        key[n]=[]
        for kind in('reversed','tangle','leak','copied-type','copied-directory'):
            repo=P.Repo(w);rng=random.Random(f'{ROUND}/{n}/{kind}');verb=rng.choice(['default','resolve','current','initial','fallback'])
            got=P.plant(repo,kind,rng)
            if not got:key[n].append(dict(kind=kind,none=True));print(n,kind,'no site');continue
            edits,new,where=got;ren={}
            if kind in('reversed','tangle'):
                edits={f:re.sub(r'\bkeep_',verb+'_',re.sub(r'\bkeep(?=[A-Z])',verb,re.sub(r'\bKeep(?=[A-Z])',verb.capitalize(),t))) for f,t in edits.items()}
            if kind=='copied-type':new={f:re.sub(r'\b(\w+)Changed\b',r'\1Ref',t) for f,t in new.items()}
            if kind=='copied-directory':
                s=rng.choice(['_common','_shared','_core']);new={f.replace(where[0]+'/',where[0][:-3]+s+'/'):t for f,t in new.items()};where=[where[0][:-3]+s]
            for f,t in {**edits,**new}.items():
                p=os.path.join(w,f.lstrip('/'));assert os.path.realpath(p).startswith(os.path.realpath(w)+os.sep)
                os.makedirs(os.path.dirname(p),exist_ok=True);open(p,'w',encoding='utf-8',newline='').write(t)
            src=repo.home.get(next((k for k in repo.home if k[1]==where[0]),None)) if kind=='copied-type' else None
            key[n].append(dict(kind=kind,where=where,files=sorted(edits) or sorted(new),source=src))
json.dump(key,open('key.json','w'),indent=1)
print(sum(not k.get('none') for v in key.values() for k in v),'faults in',len(key))
