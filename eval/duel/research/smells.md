# Separation-of-concerns detections for a textual, deterministic analyzer

**Reading key.** *Src* = what an opened source says. *Inf* = my inference or proposed adaptation, untested. A "unit" is a declaration block (needs only declaration lines and indentation or blank lines). "Use" = file A uses a name declared in file B. Published precision comes from full parsers, mostly on Java; none of it transfers to your analyzer unmeasured.

## Ranked list

### 1. Machine work in business files: learn the machine vocabulary from the repo
- **Finds:** units in business files doing I/O, protocol, format-conversion or framework work (your half-recall gap).
- **Src:** Garcia's *Connector Envy* is a component doing communication, coordination, conversion or facilitation that belongs in a connector; it can be acceptable where performance matters more [1]. Identifier-text similarity (TACO, TF-IDF + LSI, camelCase split, stemming, stop words) detects method-level Feature Envy at 67% precision / 72% recall [2].
- **Compute (Inf):** (a) seed "machine files" = those you already classify as machine or adapter, plus those using external or machine names; (b) TF-IDF over words, giving a machine centroid and a domain centroid (domain files with no seed words); (c) score each *unit*, not file: sim(unit, machine) − sim(unit, domain); (d) propagate one hop: a unit that mostly uses names declared in machine files is machine work even with innocent words. Report when text and use agree, or the margin is large.
- **Threshold:** none published. Calibrate on your labelled cases. Also seed Garcia's four categories as word lists, one per category, so the report can name the kind of work.
- **False alarms:** domains whose language is technical ("message", "stream", "render", "session"); ports that *name* a machine concern without doing it. Fix: drop words that are frequent in domain declarations; exempt units with signatures only.

### 2. Unit in the wrong place (lexical feature envy / misplaced class)
- **Finds:** a unit or file whose words and uses belong to another directory; also a route to the single against-direction uses you miss.
- **Src:** TACO: score = sim(unit, closest other class) − sim(unit, own class); same for packages [2]. Overall Feature Envy 67% precision, 72% recall (JDeodorant: 57/69). Developers judge semantic (textual) coupling closer to their own view than structural, dynamic or change coupling [3]. Lanza–Marinescu's structural rule: foreign accesses > FEW, local-access ratio < 1/3, providers ≤ FEW [4].
- **Compute (Inf):** the TACO difference, AND at least FEW uses of the other side, AND own-directory share of uses < 1/3, AND at most FEW providers.
- **Threshold:** FEW = 5 in one tool's implementation [5]; 1/3 from [4]. **Do not copy TACO's cut-off** (the median of non-zero scores per system [2]); it flags half the candidates by construction.
- **False alarms:** composition roots, mappers, adapters and tests envy by design. Exempt files that use names from many layers and declare little, and test paths. In [6], developers' recognition of Feature Envy varied (original developers 70%), so report as lower confidence.

### 3. Rules duplicated inside functions (block clones)
- **Finds:** the same decision or calculation written twice inside otherwise different functions.
- **Src:** SourcererCC: bag of tokens per block; clone when shared tokens ≥ ⌈θ·max(|A|,|B|)⌉; benchmark setting θ = 70%, ≥ 6 lines; 91% precision (355/390 sampled pairs). False alarms were unrelated uses of a common API and similar assertion-style tests [7]. PMD CPD's examples use 100 minimum tokens and it can ignore identifiers and literals (off by default) [8]. Juergens: 52% of clone groups were inconsistent; 28% of those unintentionally; 15% of inconsistent groups were faulty [9].
- **Compute (Inf):** sliding windows or indentation blocks of 6–15 lines; bag of words *and* literals; SourcererCC overlap, indexing only each block's rarest tokens. Rank first: pairs in different directories, containing comparisons, numbers or strings, and *nearly* equal (one literal or operator differs: likely drift).
- **False alarms:** imports, data tables, builders, generated code, tests, deliberate per-adapter symmetry. Require a condition or arithmetic in the block; skip blocks of mostly common words.

### 4. God file/class as a conjunction, never size alone
- **Finds:** a large unit holding unrelated jobs and reaching into much foreign data.
- **Src:** God Class = foreign data > FEW AND complexity ≥ VERY HIGH AND cohesion TCC < 1/3 [4]; one tool uses 5 / 47 / 0.33 [5]. Developers rated God Class among the most severe smells and always recognized the sampled instances [6]. TACO "Blob" = 1 − mean pairwise text similarity between methods: 70% precision, 79% recall (structural DECOR: 62/57) [2].
- **Compute (Inf):** size in top 5–10% of the repo (complexity proxy: count of branch words and indentation depth) AND foreign names used > 5 AND mean pairwise TF-IDF similarity of its units low for this repo (bottom quartile). Show the word clusters as the proposed split.
- **False alarms:** registries, constants, schemas, generated clients, facades, test suites. Exempt files that are mostly declarations with no branches.

### 5. Single uses against the direction
- **Finds:** your missed third.
- **Src:** Instability I = out/(in+out); Arcan flags a component when >30% of its dependencies are less stable than itself [10]; dependency-cruiser's `moreUnstable` flags *each* such edge [11]. Practitioners called unstable dependency "detrimental but not critical" [12]. ArchUnit's `FreezingArchRule` records existing violations and reports only new ones [13].
- **Compute (Inf):** do not use I alone. Vote per directory pair: forward n, backward k; flag every backward use when k/(n+k) is small. For single uses with no pair history, vote by *role* (domain/application/adapter, from path words and #1), then by I gap. One use from a domain role into an adapter role should need no majority.
- **False alarms:** type-only or interface references, event names, shared-kernel files. Exempt targets that are used from every role; mark declarations-only targets low.

### 6. Directory holding several unrelated things (feature concentration)
- **Src:** Designite: LCC = disconnected subgraphs / classes in the component; flag if > 0.2, chosen by manual tuning [14]. In a small industrial study, perceived severity of package-cohesion and god-component smells rose with this value [15].
- **Compute:** directly from your use graph, per directory, counting only intra-directory uses. Require ≥ 5 files (Inf; Designite uses that floor for another smell [14]). Confirm with low cross-cluster vocabulary overlap.
- **False alarms:** directories organized by layer (`adapters/`, `utils/`, `handlers/`): siblings are meant to be independent. In [15], developers rejected such cohesion and scatter findings on a layered system. Suppress for role-named directories.

### 7. Siblings that must not know each other
- **Finds:** adapter→adapter, feature→feature.
- **Src:** ArchUnit onion rule: no adapter may depend on another [13]. import-linter layers treat `|`-separated siblings as independent by default, and check indirect chains [16].
- **Compute (Inf):** if ≥ 3 siblings and most sibling pairs have zero uses, report each link that exists. No threshold published.
- **False alarms:** a shared base or helper sibling: exempt one used by most others.

### 8. Skipped layers
- **Src:** import-linter's layers contract lets a top layer import any lower one [16]; ArchUnit can forbid it with `mayOnlyBeAccessedByLayers` [13]. I found no precision data for inferred skip detection.
- **Compute (Inf):** infer A→B→C; flag A→C only when A reaches C through B in ≥ 90% of cases (my starting value) and B wraps C (B declares names mirroring C's).
- **False alarms:** high. Domain types legitimately cross layers. Restrict to targets in persistence/IO roles; off or low-severity unless the user declares layers.

### 9. Scattered functionality (shotgun sites)
- **Src:** Garcia: several components realize one concern, at least one also handling an unrelated one [1]. Designite: one method reaching ≥ 2 external components, occurring more than once [14]. In [15], only 1 of 3 sampled instances was accepted.
- **Compute (Inf):** find rare foreign-name pairs or literal sets (status strings, event names, config keys) that recur in units in ≥ 3 directories. The literal version is the most useful: it is a rule with no single owner.
- **False alarms:** logging, errors, i18n, wiring. Drop names used very widely.

### 10. Longer cycles, ranked by shape
- **Finds:** A→B→C→A across directories, which your two-way check misses.
- **Src:** Cycles and god components were the smells practitioners cared about most [12]. DV8 reports strongly connected file sets and package cycles; package cycles had the smallest maintenance impact of its patterns [17]. dependency-cruiser can report only runtime cycles by excluding type-only edges [11].
- **Compute:** Tarjan SCC on the directory graph; report the fewest, weakest edges that break it, not every cycle.
- **False alarms:** parent/child folders, framework-mandated back-references, type-only edges.

## Improving what you already have
- **Hubs:** Arcan: in and out both above the median and |in − out| < ¼ of total [10]. DV8 *Crossing* wants fan-in and fan-out ≥ 4 plus co-change > 2, and was among the two costliest patterns [17]. Practitioners were split on hubs (often intentional) [12]; utility packages were a reported false positive [15]. The two-sided test removes pure utilities.
- **Copies:** near-miss copies that differ in a few places deserve top rank [9].
- **Optional git:** DV8 *Unstable Interface* (≥ 10 affected dependents, co-change > 2) and *Modularity Violation* (no structural link, co-change > 2) need history [17]. Keep behind a flag.
- **Ratchet:** freeze accepted findings and report new ones [13]; Packwerk records them in todo files. Shopify found violations arrived faster than teams fixed them, and fixes chasing the checker sometimes added indirection [18].

## Not worth it
- **LCOM variants:** in a developer-rated test, existing implementations did poorly; the authors call the picture "very inaccurate and misleading" [19]. They also need field access, which you lack.
- **Martin's abstractness and distance from the main sequence:** abstractness needs language semantics. I found no empirical validation in a brief search (absence of evidence).
- **Dense structure** (average degree > 5 [14]): one repo-wide number with nothing to fix at a location.
- **Lines-of-code god component alone** (Designite: > 30 classes or 27,000 LOC [14]): you already flag long files; 2 of 4 sampled were rejected [15].
- **Data class, middle man, lazy class, long parameter list, inappropriate intimacy:** developers generally did not see these as problems [6].
- **A "single level of abstraction" score:** my one search found no validated measure. Nearest proxy (Inf): a unit mixing calls to repo-declared names with low-level words from #1; treat that as #1, not a separate smell.

## Measuring "more problems, no more false alarms" (Inf)
Label 30–50 findings per detector on 3–4 repos, including one layered and one feature-organized. Ship a detector only if precision is no worse than your current set's. Arcan's own industrial check was 70% overall on a small sample [15], a realistic bar. Require two independent signals (words + uses, or use + role) wherever possible.

## Sources (all opened; [3], [6], [7] via downloaded PDF)
1. Garcia et al., bad-smell catalogue: https://jgarcia.ics.uci.edu/wp-content/uploads/10.1.1.183.9958.pdf
2. Palomba et al., TACO: https://fpalomba.github.io/pdf/Conferencs/C10.pdf
3. Bavota et al., perception of coupling: https://people.lu.usi.ch/bavotg/papers/icse2013_Coupling.pdf
4. Detection-strategy lecture slides (after Lanza & Marinescu; book not opened): https://homepages.dcc.ufmg.br/~figueiredo/disciplinas/lectures/detection-strategy_v01.pdf
5. cha-core god_class (one tool's numbers): https://docs.rs/cha-core/1.7.0/src/cha_core/plugins/god_class.rs.html
6. Palomba et al., "Do they really smell bad?": https://people.lu.usi.ch/bavotg/papers/icsme2014_smells.pdf
7. Sajnani et al., SourcererCC: https://cs.uwaterloo.ca/~m2nagapp/courses/CS846/1171/papers/sajnani_icse16.pdf
8. PMD CPD: https://docs.pmd-code.org/latest/pmd_userdocs_cpd.html
9. Juergens et al., "Do code clones matter?": https://arxiv.org/pdf/1701.05472
10. Sas et al., smell evolution (Arcan definitions): https://arxiv.org/pdf/2203.08702
11. dependency-cruiser rules: https://raw.githubusercontent.com/sverweij/dependency-cruiser/HEAD/doc/rules-reference.md
12. Sas et al., perception of smells (21 practitioners): https://arxiv.org/pdf/2110.06750
13. ArchUnit guide: https://www.archunit.org/userguide/html/000_Index.html
14. Sharma et al., design vs architecture smells (Designite rules): https://www.tusharma.in/preprints/architecture_smells.pdf
15. Arcelli Fontana et al., industrial evaluation: https://personales.upv.es/thinkmind/dl/conferences/icsea/icsea_2020/icsea_2020_1_100_10042.pdf
16. import-linter layers: https://import-linter.readthedocs.io/en/stable/contract_types/layers/
17. Mo, Cai, Kazman et al., anti-patterns (DV8): https://www.cs.drexel.edu/~yc349/papers/2019/tse2019.pdf
18. Shopify, Packwerk retrospective: https://shopify.engineering/a-packwerk-retrospective
19. Sharma & Spinellis, code quality metrics: https://arxiv.org/pdf/2012.12324

*Not opened, so not relied on: the Marcus/Poshyvanyk C3 paper (its cohesion formula is cited as TACO restates it), NiCad's paper, NDepend and deptrac documentation.*
