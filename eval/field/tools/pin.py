import subprocess,sys
SPLIT={'dev':'ddd-by-examples/library kgrzybek/modular-monolith-with-ddd ThreeDotsLabs/wild-workouts-go-ddd-example django-oscar/django-oscar solidusio/solidus actualbudget/actual LemmyNet/lemmy miniflux/v2 stemmlerjs/ddd-forum CodelyTV/php-ddd-example'.split(),
'sealed':'dotnet/eShop citerus/dddsample-core saleor/saleor maybe-finance/maybe killbill/killbill documenso/documenso netbox-community/netbox meilisearch/meilisearch go-gitea/gitea Sairyss/domain-driven-hexagon ardalis/CleanArchitecture bitwarden/server'.split()}
print('split\trepository\tcommit')
for s,rs in SPLIT.items():
  for r in rs:
    c=subprocess.run(['gh','api',f'repos/{r}/commits/HEAD','--jq','.sha'],capture_output=True,text=True).stdout.strip();print(s,r,c,sep='\t')
