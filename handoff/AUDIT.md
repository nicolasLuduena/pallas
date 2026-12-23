# Brief for independent auditors

You did not write this package. Assume it is wrong until shown otherwise. Follow BRIEF.md for environment, landing and limits.
1. Read the ground truth BEFORE the port, and list what a correct implementation must do. Then read the code against your list.
2. Check PORTING.md against the Rust source or spec yourself, item by item: anything missing, renamed or quietly narrowed?
3. Check where test expectations come from. Regenerate a sample from the oracle yourself. Expectations copied from our own output do not count.
   Look for tests that pass without doing what their name says: early returns, environment switches, empty loops, unread files.
4. Mutate: at least 25 plausible bugs of your own choosing (not the author's list), one at a time, run the package's tests, and record caught or survived. Revert every one. A survivor needs a new test or a proof that the mutant is equivalent.
5. Attack: hostile input, traps (overflow, bounds, recursion, huge allocation), protocol-version and historical behaviour.
6. Fix confirmed bugs with a test that fails first, and land. Do not rewrite style. Never leave a mutation behind: finish with a clean `git diff` against what you landed.
Report (under 250 words): verdict (sound / sound with fixes / not sound), each finding with severity and evidence, mutation counts, fixes landed, what you did not check.
