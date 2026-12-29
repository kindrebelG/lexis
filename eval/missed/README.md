# A change one copy got and the other did not

`lexis review` asks about it when a function was changed, a copy of it elsewhere was not, and the copy still has at least 90% of the
steps that were replaced. It is a question and never fails a build. The idea is from Juergens and others, *Do Code Clones Matter?*
(ICSE 2009, <https://arxiv.org/abs/1701.05472>): about every second difference between copies that nobody intended was a fault, but only
3 to 23% of all differences were. So it has to be rare, and exact about where.

## Rules, written before any commit was looked at

300 ordinary commits each (newest first, no merges, 1 to 60 code files), against their parents, from `~/.cache/lexis/bench/full`.
Tuning: excalidraw, helix, nest, pretalx, query, redash. Held out, once: immich, ripgrep, traefik, trigger.dev, trpc, vite.
Pass, held out: it speaks on at most 3% of the commits, and of what it says, read in the source, in at least half the
same change would make sense in the copy.

## Result: quiet enough, not right often enough. Not in lexis

| | commits | speaks on | worth asking |
|---|---|---|---|
| tuning | 1,623 | 2 | 1 |
| **held out** | 1,599 | **5** (0.3%, at most 3% allowed) | **2** (at least half wanted) |

One reader, who also wrote the rule. The three good ones: helix `627dca3` keeps a malformed message from dropping the connection to a language
server, and the copy for debug adapters still drops it; immich `2bdc347` shows the reason an SMTP check failed in one of two endpoints; traefik
`dcbe752d` makes a client's rate limits settable for one of several Kubernetes providers. The four others are new needs of one side only:
three change what the function is for (traefik `e9e71532`, `3d7a770c`, `bcf768ee`), one its data structure (nest `0fd505b`).

What we take from it: the good ones were small and changed how an error or a client is handled, the bad ones brought in names only their own side
knows. That is a guess from seven cases, to be tried on other repositories, not on these. The rule is in `rule.patch` (it applies to
`1b84102`), `replay.py` runs it. Whether agents would act on it was not tested, because the rule did not get that far.
