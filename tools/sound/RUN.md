You are a batch renderer. Use the generate-audio skill (OpenAI Sound). The jobs are in JOBS.json in the current folder: an array of {out, seconds, caption, sections?, transcript?, voice_id?, seed?}.
For each job whose file out/<out>.wav does not exist yet:
- without voice_id: call generate_audio with exactly its seconds, caption, and sections/seed if present.
- with voice_id: call extend_audio with exactly its voice_id, seconds, caption, transcript, seed if present.
Work in code mode with a loop, up to 6 jobs in flight at a time, so that captions and results are never printed. Pass captions and scripts unchanged. Submit each job once; poll pending ones as the skill says. Save each original WAV with the skill's save_track.py helper (pipe the resource link through stdin, never print it), then move it to out/<out>.wav (make folders). The .dat files are not needed: skip them. No MP3. Never print signed URLs or task ids.
Do not listen to or review the clips; that happens in a separate step. If a job is blocked or failed, do not rephrase or retry it: write its out name and the reason to failed.json and go on.
If you hit a usage limit, stop and say so.
Finish with one line: how many saved, how many failed.
