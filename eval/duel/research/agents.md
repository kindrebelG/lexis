# Analyzer report design for small agents and one-minute human reading

**Your numbers, re-cut (inference; assumes 6/35 and 13/35 are part of the same 100 faults).** Faults the tool claims: 57/65 found with it, 44/65 without (+13). Faults it does not claim: 6/35 vs 13/35 (−7). So the job is to keep the +13, win back the −7, and recover the 8 claims still dropped. The 57 vs 63 total is within noise (two-proportion z≈0.9); even 6/35 vs 13/35 is borderline (z≈1.9). Re-measure with repeats.

Strength: **A** = measured in a setting close to yours; **B** = measured, but other task, humans, or other models; **C** = vendor advice or my inference.

## Ranked decisions

**1. Look before being told: two commands, not one report.** `arch map` prints the layout, unjudged leads and unchecked categories. The agent writes its own findings. `arch claims` then prints claims.
- Sources: reviewers given an LLM draft stayed on flagged lines, kept most of its issues, found more low-severity and no more high-severity issues, and saved no time [1]. Radiologists who committed to an answer before seeing AI agreed with it less, right or wrong, at no extra time [2]. "Cognitive forcing" reduced over-reliance more than explanations did, but users liked it least [3].
- Strength B. Risk (from [2]): some of the +13 may be lost, since agreement with correct advice also falls.
- Test: three arms (one report; map then claims; claims then map). Score claimed and unclaimed faults separately. If agents skip step one, have the harness run it, or run a blind agent and a tool agent and take the union.

**2. Do not rely on a "this tool may miss things" sentence. Turn each blind spot into a task with a command.**
- Sources: chain-of-thought, "ignore the anchor" and reflection did not reliably remove anchoring in LLMs [4]. In an LLM judge, a "disregard prior scores" warning did not reduce the total shift (one model and task) [5]. Prompt defences against biasing context in vulnerability review were insufficient; for one model they made it worse [6]. A prompt to *verify with more tool calls* did cut adoption of wrong tool output, modestly (search 75→70%, sub-agent 39→35%, code 40→30%) [7].
- Strength B (LLMs, other tasks).
- Test: swap a caveat paragraph for 3–4 "not checked → run X, answer Y" items. Measure unclaimed-fault recall.

**3. Never need `head`. Default output ≤60 lines, complete, and it says so on line 1.**
- Sources: Anthropic caps tool output and advises that truncation messages tell the agent how to continue [8]. In a coding-agent ablation, a 100-line file window resolved 18.0% of tasks, 30 lines 14.3%, whole file 12.7%; summarized search 18.0% vs iterative paging 12.0%, *worse than no search* (15.7%) [9].
- Strength B for short and summarized; C for 60 lines.
- So: no pagination of the default view. Detail lives behind `arch show ID`. Cap each section and print "+N more: command".
- Test: log `head`/`tail` use and which IDs ever enter the context.

**4. Claims are a numbered checklist needing one verdict each, at most about 10.**
- Sources: with many simultaneous instructions, models mostly omit rather than garble, and small models fall off early (e.g. 94–100% at 10, 42–96% at 50); earlier items are favoured [10]. Position effects in instruction following are model-dependent [10].
- Strength B (keyword task, not review).
- So: stable IDs, worst first, and a last line listing every ID to answer as `confirmed / rejected / unsure`. More than 10: group by root cause ("7 files import the DB adapter" is one claim).
- Test: count IDs with no verdict, with and without the closing list. This targets your 8 dropped claims.

**5. A separate "unproven leads" list: places to open, no verdict implied.**
- Sources: highlighting cannot mark code that is missing; participants fixed flagged errors and submitted the omission [11]. Google and Facebook trade false alarms against misses; filtering uncertain reports hides real bugs [12][13].
- Strength C that leads raise recall (inference). Mixed short output and two item types may dilute attention.
- So: each lead says why it is odd and what question to answer. At most 6, ranked, one per directory or category, so they pull attention *away* from claimed files.
- Test: plant faults the analyzer cannot prove; compare recall with and without leads, and the false reports leads cause.

**6. Coverage table that includes empty categories, with three distinct states:** `N claims`, `0 (method)`, `not checked`.
- Sources: none found testing this. Silent truncation and unstated scope are my concern, not a result. Strength C.
- Risk: "0" reads as "clean" and anchors. Always name the narrow method: `0 by import scan`.
- Test: plant faults in "0" and "not checked" categories and see which wording gets them looked at.

**7. Only high-precision findings are claims; the rest are leads. Label the basis.**
- Sources: Tricorder requires new checks to be understandable, actionable and under 10% effective false positives, where "effective" means the developer took no positive action; overall rate just under 5% [12]. A binary low/high reliability label moved agents' reliance, though adoption of wrong output stayed high [7].
- Strength A for people, B for agents.
- So: `proven` (an edge exists, shown) vs `judgement` (a rule of thumb). Measure per-rule precision on your planted set and real repos; demote rules under 90%.

**8. Each finding is claim, evidence, why, fix, and a way to refute it, in two lines.**
- Sources: developers preferred messages with a complete argument when no fix was offered, and accepted weaker structure when there was a fix [14]. Anthropic: a concise format used 72 tokens against 206 detailed; keep IDs needed for follow-ups [8]. In LLM filtering of analyzer alarms, adding the trace plus a checklist usually raised F1 (e.g. 0.69→0.88), bundled, and two cases got worse [15].
- Strength B. The refute line is my inference.
- Test: verdict accuracy on true and planted-false claims, one-line vs two-line.

**9. For the person: a diff mode that shows only new findings.**
- Sources: same analysis, batch lists got near-zero fix rate, review-time comments over 70%, false positives believed under 20% [13]. Tricorder focuses on changed lines [12].
- Strength A for people; no evidence about agents.
- So: `arch map --since REV`; same layout; top of report is one screen.

**Leave out** (inference): health scores, praise, "no major problems", long rule descriptions, raw metrics tables.

## Cheapest test loop
1. Offline replay first: one model call per variant over saved report text plus the few relevant files; score verdict coverage and ID omissions. Minutes and cents.
2. Then agent runs on planted faults: same faults per arm, ≥3 repeats, paired per fault. Report claimed recall, unclaimed recall, false reports, tokens. Do not judge on total recall.
3. Change one thing at a time, in order 1, 4, 2, 5.

## Mock-up (two commands, 36 lines)
```
$ arch map                                   # complete: 17 lines, nothing cut
repo: shop  143 files  layers: domain <- application <- adapters <- main
STEP 1 of 2. Claims are held back. Look first, then run `arch claims`.

LEADS (unproven; open each, answer the question)
 L1 domain/order.ts:40      reads process.env?  Is config leaking inward?
 L2 app/checkout.ts         310 lines, 9 deps.  Business rules or wiring?
 L3 ports/payment.ts:12     port returns `StripeCharge`.  Vendor type in the contract?
 L4 adapters/http/cart.ts   computes a total.  Is that rule also in domain?

NOT CHECKED (the tool cannot see these; do one probe each)
 N1 rules duplicated in different words   rg -n "total|discount|tax" src
 N2 ports that mirror one vendor's API    arch ports
 N3 side effects hidden in domain calls   rg -n "Date.now|random|fetch\(" src/domain
 N4 tests needing real infrastructure     rg -ln "createConnection|listen\(" test

Write your findings for L1-L4 and N1-N4, then: arch claims

$ arch claims                                # complete: 17 lines, nothing cut
STEP 2 of 2. These cover import structure only. Keep your own findings.

C1 proven     domain -> adapter   domain/pricing.ts:3 imports adapters/db/rates
   breaks: inward-only rule. fix: port in domain. refute: import is type-only
C2 proven     cycle               app/orders.ts:5 <-> app/stock.ts:8
   breaks: no cycles. fix: move shared type. refute: one side is type-only
C3 proven     adapter -> adapter  adapters/http/cart.ts:9 imports adapters/db/cart
   breaks: go through a port. fix: inject port. refute: file is composition root
C4 judgement  unused port         ports/audit.ts:1 has no implementation
   fix: delete or implement. refute: wired by reflection or config

CHECKED      inward deps 1 | cycles 1 | cross-adapter 1 | ports without impl 1
             impls without port 0 (by class `implements` only)
NOT CHECKED  see N1-N4
detail: arch show C1    around a file: arch deps <file>
Answer every ID: C1 C2 C3 C4 = confirmed | rejected | unsure, then your L/N findings.
```

## Sources (all opened; some only as fetch-tool summaries or text extracts)
1. https://arxiv.org/html/2411.11401v3 (29 developers)
2. https://arxiv.org/abs/2205.09696 (abstract; 19 radiologists)
3. https://arxiv.org/abs/2102.09692 (abstract; 199 people)
4. https://arxiv.org/html/2412.06593v2
5. https://arxiv.org/pdf/2608.25869 (§6)
6. https://arxiv.org/html/2606.30587v1 (first two-thirds; single runs)
7. https://arxiv.org/pdf/2609.05587 (§5)
8. https://www.anthropic.com/engineering/writing-tools-for-agents
9. https://arxiv.org/html/2405.15793v3 (Table 3)
10. https://arxiv.org/html/2507.11538v1 ; https://arxiv.org/pdf/2510.14842
11. https://arxiv.org/pdf/2302.07248
12. https://abseil.io/resources/swe-book/html/ch20.html
13. https://discovery.ucl.ac.uk/10084236/1/O%27Hearn%20AAM%20scaling-static-analysis-at-facebook.pdf
14. https://www.microsoft.com/en-us/research/publication/how-should-compilers-explain-problems-to-developers/ (abstract)
15. https://arxiv.org/html/2510.02534v1
