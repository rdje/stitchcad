# Prepare retained history once per checkout

- **Type:** `decision`
- **Date:** `2026-12-05`
- **Status:** `active`
- **Owner / source:** `SPINE.24.archive`, D549. The director delegated the checkout recovery decision.

answers: "how does a fresh checkout get the historical archive?"

Use `bash scripts/history_archive.sh prepare` after a full clone. It uses published revision
`9bbc0bffa24640a5b722f5062bc98fa187e3aa63` to recover missing archive backing and catalog files
on the checkout's filesystem. It compares existing files and verifies a complete candidate
before installing any missing files. Ordinary list, read and materialize commands then work
offline. The published revision supplies the immutability comparison after the index migration.
The authored Markdown drafts stay tracked until they have a published replacement source.

This changes the checkout delivery boundary in [the generation decision](decision_history-generations.md).
The published objects preserve the contents that had been shipped in each checkout. The current
index keeps the preparation and proof tooling and the authored draft inputs.
