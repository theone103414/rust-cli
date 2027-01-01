---
description: Work on a task while minimizing unnecessary context and tool output
argument-hint: [task]
---

Complete this task using a focused context budget:

$ARGUMENTS

Guidelines:

- Reuse relevant information already present in the conversation; do not reread or restate it.
- Search for specific symbols, filenames, and call sites before opening files. Read only the smallest relevant ranges.
- Avoid broad directory listings, whole-repository dumps, and repeated reads. Expand inspection only when evidence requires it.
- Make the smallest complete change, then run the narrowest relevant verification. Do not skip required tests or safety checks to save tokens.
- Keep progress and the final response concise. Report important findings, decisions, and verification results; omit routine narration.
- If the task is ambiguous in a way that changes behavior or scope, ask one focused question before making that decision.

Optimize for useful evidence per token, not minimum token count at the expense of correctness.
