# Bot response corpus

`reported-expert-game.json` contains expanded card-number decks, a fixed seed and
93 recorded actions/answers from the reported slow-game pattern. Account and match
identifiers, player/deck names and transport records are excluded. Replaying the
inputs reaches the same seat-1 victory; tests do not load private scratch files.

The test-only adapter in `src/test_corpus.rs` owns the fixed response cases and
ordinary/complex targets. Both the search benchmark and API drive acceptance use
that adapter. Setup/replaying the fixture is outside each measured response.

Ordinary cases are inputs 7, 8, 20 and 22 (5 seconds). Complex cases are inputs 43,
44, 75, 85, 86 and 90 (10 seconds). These cases were classified before optimization.
The measured interval ends when the human can choose or the game ends; consecutive
bot choices share one allowance. Animation is excluded.

`real_card_response_measurements` reports every case and breach; a zero process
exit alone does not establish latency acceptance. `reported_expert_latency` asserts
one selected case; `real_card_expert_api_drive_latency` asserts the complete fixed
corpus through the API's actual bot drive, including projection and progress guards.
These timings exclude HTTP transport, storage and display enrichment.
