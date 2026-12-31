# lexis

A static analysis and code visualization tool, for humans and for agents. It's meant to help you grok the architectural state of a project from a high level.

> [!NOTE]
> lexis is a working title. It spends all day reading the names in other people's code, and I'm still working on one for it.

It's also an experiment. Commands and output may still change, and its findings are hints, so look before you act on one. [What we tested](#what-we-tested) has the failures in it too.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/honeycomb-dark.png"><img src="docs/images/honeycomb-light.png" alt="lexis drawn as a honeycomb: each patch is a folder, with the code the rest is built on in the middle"></picture>

This is lexis, drawn by itself. Every patch is a folder, and a longer file gets more cells. The middle is what the rest is built on. Orange code does I/O: files, the network, a database, another program, or the browser itself (its page, canvas, sound, video). `core` doesn't have a speck of orange, which is how it gets to be called core. `eval` is mostly orange because it's a pile of scripts that read and write files.

The honeycomb is built on the ideas of ports and adapters, also known as hexagonal architecture, and yes, that's why hexagons. In that style the core knows nothing about files, networks or databases, and adapters at the edge do the talking. So if a project follows it, you'd see a plain middle with the orange around the rim. If there's orange in the middle, something in your core is talking to the outside world.

The same code in the other main views:

| Boxes | Dependencies | History |
|---|---|---|
| <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/boxes-dark.png"><img src="docs/images/boxes-light.png" alt="The same code as boxes in boxes"></picture> | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/tree-dark.png"><img src="docs/images/tree-light.png" alt="The same code as a tree from what uses to what is used"></picture> | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/time-dark.png"><img src="docs/images/time-light.png" alt="The same code as bands that grow over time"></picture> |
| Folders inside folders | Who uses whom, left to right | How each folder grew |

And in three of the nine experimental ones:

| Building | Transit map | Spine |
|---|---|---|
| <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/building-dark.png"><img src="docs/images/building-light.png" alt="The same code as a building, each part standing on what it uses"></picture> | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/metro-dark.png"><img src="docs/images/metro-light.png" alt="The same code as a transit map"></picture> | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/spine-dark.png"><img src="docs/images/spine-light.png" alt="The same code as a list of parts joined by arcs"></picture> |
| Each part stands on what it uses | Lines lead down to what the rest is built on | Every part, its size, and its links |

It reads TypeScript, JavaScript, Rust, Python and Go, and [Verilog](docs/circuits.md) if you build that in. It never changes your code. There's no AI model in it, so the same code always gives you the same map.

## Install it

### On an Apple Silicon Mac

You don't need Rust for this. The repository is private, so be signed in to GitHub.

1. Download `lexis-mac-apple-silicon.zip` from the [latest release](https://github.com/kindrebelG/lexis/releases/latest).
2. Unzip it, if Safari hasn't already.
3. In Terminal, run `sh ~/Downloads/lexis-mac-apple-silicon/install.sh`

That puts `lexis` in `~/.local/bin`. If your shell doesn't look there, the script prints the line that fixes it. Apple hasn't notarised lexis, so the script also takes macOS's quarantine mark off that one copy, and leaves Gatekeeper on. It's a short script, if you'd rather read it first. To remove lexis, delete `~/.local/bin/lexis`.

### From source

You need [Rust](https://rustup.rs) 1.97 or newer, and Apple's command line tools (`xcode-select --install`).

```sh
gh repo clone kindrebelG/lexis
cd lexis
cargo install --path . --locked
```

That took about 100 seconds on a 16-core M3 Max, and it leaves 700 MB in `target/`.

<details>
<summary>Linux, Windows and Intel Macs</summary>

On Linux or any Mac, with [`gh`](https://cli.github.com) signed in:

```sh
gh api repos/kindrebelG/lexis/contents/install.sh -H 'Accept: application/vnd.github.raw' | sh
```

It downloads the latest release, checks it, and puts it in `~/.local/bin`. Windows builds are on the [releases page](https://github.com/kindrebelG/lexis/releases).


</details>

## Try this first

Pick a project you know well, so you can argue with the map:

```sh
cd your-project
lexis
```

Your browser opens with a map of it. Pick a view on the left, click a part to see what uses it and what it uses, and press Esc to let go.

Then leave it running and get back to work. Every time you save, the map catches up and lists what has changed since you started. If your last save made two folders depend on each other, it says so while you still remember why.

Only your own computer can open that page. To send the map to somebody, `lexis model . --html map.html` writes it to one file.

## Connect your agent

One line, once, in your project:

```sh
claude mcp add lexis -- lexis mcp    # Claude Code
codex mcp add lexis -- lexis mcp     # Codex
```

Then ask it something like "use lexis to tell me what this project is built on". `lexis agent` prints this again, with what to do for other agents. There's more under [Working with agents](#working-with-agents).

## How to read the map

Four main views, and they all go down to single functions:

- **Honeycomb** and **Boxes** put what the rest is built on in the middle, and what little or nothing uses at the edge. If the thing in the middle turns out to be `utils`, you probably knew.
- **Fractal honeycomb** (experimental) gives every part a comb of its own, with its I/O on its rim, around what the rest is built on. It suits projects where each feature keeps its own adapters. lexis puts the orange on the rim, so look at how much there is, not at where it is.
- **Dependencies** hangs everything on whatever uses it most.
- **History** shows how it grew.

Below them are nine experimental ones. They draw the whole project as a couple of dozen parts, each a folder or a large file:

- **Building:** every part stands on what it uses. Try this one first.
- **Transit map, Circuit, Orbits, River, Strands:** the same links as lines, chips, rings, water and threads. Some projects suit one better than another.
- **Spine, Foldout, Type cases:** closer to a printed page. They show how much each part is used, and by whom. Codex designed these three.

All of them are drawn from the same analysis, so they can't disagree about the facts.

Orange in the main views means I/O. You usually want that near the edge, so the middle can be tested without a database. If your project's whole job is files or the network, expect a lot of it.

A circle is a group of files, or parts, that all use each other, directly or through others. Have a look, but don't assume it's wrong. We had agents read 143 circular links between files, in nine projects. 100 did no harm, 43 had a small cost (often a constant or a small type that lives in the wrong file), and nobody could show worse than that ([the study](eval/elegance/CIRCLES.md)).

You can also colour the main views by how often files change, how much other code leads to them, what your tests ran (it reads `lcov.info`), or what's written twice.

## What you can ask it

| You want to know | Run |
|---|---|
| what this code is about, and what to change first | `lexis model .` |
| what's wrong with its design, with the lines to look at | `lexis audit . --brief` |
| how easy it is to change, in any language | `lexis scan .` |
| where a name lives, and who uses it | `lexis about . snapshot` |
| which folders are tied to the most others | `lexis parts .` |
| what the others rely on in one folder | `lexis parts . src/cli` |
| how it got like this | `lexis history .` |
| if your change broke an import or crossed a boundary | `lexis review`, or `lexis review main` |
| if the architecture got worse | `lexis fitness main` |
| if your work and somebody else's break each other | `lexis conflicts` |

`review`, `fitness` and `conflicts` read branches straight from git, and include what you haven't committed yet. On lexis itself (39,000 lines, M3 Max) every command here answers in about a second or less.

## Working with agents

`lexis mcp` serves most of these to an agent, as read-only tools. For Claude Code:

```sh
claude mcp add lexis -- lexis mcp --root .
```

Or take the plugin. It brings the same tools, and tells the agent when to use them and what they don't see:

```sh
claude plugin marketplace add kindrebelG/lexis
claude plugin install lexis@lexis
```

While `lexis live` is running, `/session` on the same address has what changed so far as JSON.

### Several at once

Say one agent is on a branch called `tax`, making `price` take a tax rate. Another one is writing a new file that calls `price` the old way. Git sees changes to two different files and merges them without a word. `lexis conflicts` compares your folder with every other worktree, and says:

```text
Changed in tax, newly used in this directory (1)
  `price` was `(Order)`, is `(Order, Tax)`, at src/order/price.ts:4
      src/billing/bill.ts:3 export const bill = (order: Order) => price(order)
```

Name a branch to check only that one, or use `--branches` for every local branch that isn't merged yet. It works for people who don't talk to each other, too.

`conflicts` and `review` also notice words that are gone from the code but live on in SQL, settings or docs. The classic is a status that was renamed everywhere except in the database constraint.

## Keep it in shape

`lexis fitness` has no score to chase. Nothing we measured can say that one codebase is better designed than another, so it compares your code with its own past, and fails when

- a new circular link shows up between folders,
- a relative import now leads nowhere, to no file or for a name no longer in it, as when a file is moved and its importers are
  not (TypeScript, JavaScript and Python; without this the numbers would look better for the links that are gone),
- a folder that did no I/O starts doing some (using the browser's page doesn't count here),
- something you declared as core does I/O, itself or through what it calls. You declare it with a line like `core src/domain` in `.lexis.fitness`.

In CI:

```sh
lexis fitness origin/main              # fails on any of those four
lexis parts . --against .lexis.parts   # fails when a folder uses one it didn't before
lexis review origin/main --fail        # stricter: fails on anything worth a look
```

`.lexis.parts` lists which folder uses which. Make it with `lexis parts . --save .lexis.parts`, and commit it. `fitness` and `review` need the git history, so set `fetch-depth: 0` in GitHub's checkout action.

`fitness` would rather be quiet than thorough. It stopped 5 of 600 ordinary commits, all for a true reason. Of 120 faults planted on purpose it caught 65, and only 12 of the 40 that brought in a database or a service.

## What we tested

I find lexis useful myself. I look at software I'm working on with it, see something I don't like, and iterate. What I haven't been able to prove is that agents left on their own do much better with it than without it. They find planted faults faster, in some of the tests, but that hasn't turned into better code. Showing that would probably take long-running work on real projects, and I haven't done that yet.

For the tests with agents we wrote the pass mark down before running anything, which is how you end up with a table that says No this often.

| Question | Answer | What happened |
|---|---|---|
| Is it right about who uses what? | Yes, but it misses some | Going by the TypeScript compiler, 99% of its links are right, and it finds 87% of all there are. Rust looked similar. Python and Go weren't measured. |
| Do agents find design faults faster with it? | Sonnet yes, Opus not clearly | Out of 100 planted ones, in one minute: Sonnet found 43.5 with lexis and 20 without, Opus 46 and 40. |
| Does `review` cry wolf? | Rarely | Quiet on 92 of 100 ordinary commits, and it found 251 of 299 planted mistakes. |
| Does `conflicts`? | Not so far | All 14 merges it flagged were broken. It missed 2 more, and all 16 came from just six different breaks. |
| Do agents repair more with it? | Yes, and they broke more | 47 of 100 faults repaired with lexis, 36 without. Repositories left broken: 5 of 10 with, 0 without. `review` looks for that now, and in a practice run it was 0 of 10. |
| Do agents look around less with it? | They did | 10 of 12 agents without lexis wrote a missing database migration, and 0 of 12 with it. `conflicts` points at the old value left in the SQL now, and the next test came out level. |
| Do agents design better code with it? | No | 24 blind comparisons: 9 won, 13 lost, 2 drawn, for 15% fewer tokens. |
| Does it help with an ordinary task? | No | 1 won, 3 lost, 2 drawn. That's only six tasks. |
| Can the map tell good code from bad? | No | Take a project known for its design and one that calls itself vibe-coded. The first has the smaller share of circular links 49.5% of the time, and more code free of I/O 63.4%. A coin gets 50%. |

The planted faults are the kinds lexis looks for, and we made and scored these tests ourselves. The rest of the numbers, and the ideas that didn't make it, are in [docs/evidence.md](docs/evidence.md).

## What it can't see

Code in a language it doesn't read isn't on the map. `lexis .` still works there, because it can go by [the words in names](docs/words.md) alone.

In the languages it does read, it doesn't follow names that a build generates, calls through strings or dependency injection, templates, queries or settings. Tests are left out too, though some commands take `--tests` to include them. So don't take "nothing found" as a compliment.

## Inside

```text
crates/tree       one neutral syntax tree for every language
crates/lang-*     a plugin for each language
crates/model      files, and links from use to definition
crates/insight    what the model says about the design
crates/explorer   the page
src/              commands, git, and the views that go by words alone
```

A language is one crate that turns a file into that tree and says what its imports mean. Nothing else knows about syntax. The tests hold lexis to its own rules: `src/core` can't do I/O, and no folder can start using another one until that's in `.lexis.parts`.
