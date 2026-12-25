---
title: Coding-Time Tracking - Codebreu
description: Optional coding-time tracking with Hackatime or WakaTime, what it sends, and how to turn it off.
---

# Coding-Time Tracking (Hackatime / WakaTime)

Codebreu can log how long you spend coding to
[Hackatime](https://hackatime.hackclub.com) or any WakaTime-compatible service.
**It is off unless you deliberately set it up**, and it is not enabled by any
default in Codebreu.

## Turning it on

1. Get your config from
   [hackatime.hackclub.com/my/wakatime_setup](https://hackatime.hackclub.com/my/wakatime_setup).
   It writes `~/.wakatime.cfg` with your `api_url` and `api_key`.
2. Install the agent binary, `wakatime-cli`. If you've used a WakaTime plugin in
   another editor you already have it in `~/.wakatime/`. If not, Codebreu will
   notice and offer to download it for you from the official
   [wakatime/wakatime-cli](https://github.com/wakatime/wakatime-cli) releases,
   in a visible terminal that shows the URL and destination first.

## What gets sent, and to whom

Heartbeats go to the `api_url` in *your*
`~/.wakatime.cfg` (Hackatime, or WakaTime, or your own server), never to
Codebreu, and never to Zed. Each heartbeat contains the file path, project name,
language, a timestamp, and whether it was a save. Your file *contents* are never
sent. Sending is handled by `wakatime-cli` itself, the same agent every other
WakaTime editor plugin uses.

## What Codebreu does

On save, and on opening or switching files
(throttled to one heartbeat per file per two minutes), it runs `wakatime-cli`
with the file path and a timestamp. That is the entire integration. Codebreu
does not read your config, does not hold your API key, and makes no network
requests of its own.

## What `wakatime-cli` does beyond that

The agent is a separate program with its own behaviour. From version
2.21 it scans local transcript logs from AI coding tools (Claude Code, Codex,
Amp, Continue, Cody, Roo Code) to attribute AI-assisted line changes, and
reports a *count* of changed lines. It reads those transcripts on your machine
whether the editor is Codebreu, VS Code, or anything else with a WakaTime
plugin. If you would rather it did not, that is a conversation with WakaTime,
not with Codebreu, but you should know it happens rather than discover it.

`wakatime-cli` also maintains an offline queue and its own logs under
`~/.wakatime/`. Run it with `--verbose --log-file <path>` to see exactly what
it collects and sends.

## Turning it off

Delete or rename `~/.wakatime.cfg`. Codebreu then does
nothing at all: no network calls, no prompts, and `wakatime-cli` is never
invoked.
