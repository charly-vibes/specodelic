#!/usr/bin/env python3
"""Corpus-wide scan of spk/specodelic invocations across pi, omp, codex sessions.
Emits one JSON line per invocation: harness, session, cwd, ts, cmd, sub, err, out."""
import json, re, sys, glob, os

HOME = os.path.expanduser("~")
# program token: spk / specodelic / path-to-binary, not preceded by '-', '/', '.' word chars
PROG = re.compile(r"(?:^|[\s;&|(`$])(?:\S*/)?(?:target/(?:debug|release)/)?(spk|specodelic)\s+([a-z][a-z0-9-]*)")
CARGO = re.compile(r"cargo\s+run\b[^\n;&|]*?--\s+([a-z][a-z0-9-]*)")
EXIT = re.compile(r"(?:exit(?:ed)? (?:with )?code|Exit code:?)\s*(\d+)", re.I)
SUBS = {"lint","graph","compile","model-check","verify","conform","audit","check","new","parse","explain",
        "doctor","init","rename","merge","refactor","migrate","orchestrate","feedback","hooks","kernel",
        "scenario","claims","completions","skill-pack","packs","guide","help","version","--version"}

PREFIX_OK = re.compile(r"^(?:\s*(?:[A-Z_][A-Z0-9_]*=\S*|time|env|timeout\s+\S+|command|exec|nice))*\s*$")
SEPS = ("\n", ";", "&&", "||", "|", "$(", "(", "`", "{", "then", "do")

def first_word(text, start):
    """True when the program token is the first word of a simple command."""
    head = text[:start]
    best, end, sep = -1, 0, None
    for s in SEPS:
        i = head.rfind(s)
        if i > best: best, end, sep = i, i + len(s), s
    if sep == "`":
        return False  # backtick span: markdown prose, not shell
    prefix = head[end:] if best >= 0 else head
    return bool(PREFIX_OK.match(prefix))

def invocations(text):
    out = []
    for m in PROG.finditer(text):
        sub = m.group(2)
        g = m.group(0)
        s = m.start(0) + (len(g) - len(g.lstrip(" \t\n;&|(`$")))
        if not first_word(text, s):
            continue
        if any(p in text[s:s+80] for p in ("<file", "<path", "<dir", "<files")):
            continue
        if sub in SUBS or sub.startswith("-"):
            # cut command at a shell separator
            start = m.start(1)
            seg = re.split(r"\s*(?:&&|\|\||;|\n|\|)\s*", text[start:], maxsplit=1)[0]
            out.append((sub, seg[:300]))
    return out

def emit(rec):
    sys.stdout.write(json.dumps(rec) + "\n")

def _records(f):
    for line in open(f, errors="replace"):
        try:
            yield json.loads(line)
        except Exception:
            continue

def _shell_calls(content):
    """Yield (call_id, command) for bash tool calls mentioning spk/specodelic."""
    for b in content:
        cmd = (b.get("arguments") or {}).get("command") if b.get("type") == "toolCall" else None
        if isinstance(cmd, str) and ("spk" in cmd or "specodelic" in cmd):
            yield b.get("id"), cmd

def _result_text(content):
    return "".join(x.get("text", "") for x in (content or []) if isinstance(x, dict))

def _emit_invocations(harness, sid, cwd, ts, cmd, out, err, f):
    for sub, seg in invocations(cmd):
        emit(dict(harness=harness, session=sid, cwd=cwd, ts=ts, sub=sub, cmd=seg,
                  err=err, out=out[-600:], file=f))

def _scan_pi_file(harness, f):
    cwd = sid = None
    calls = {}
    for d in _records(f):
        if d.get("type") == "session":
            cwd, sid = d.get("cwd"), d.get("id")
        m = d.get("message") or {}
        role, c = m.get("role"), m.get("content")
        if role == "assistant" and isinstance(c, list):
            for cid, cmd in _shell_calls(c):
                calls[cid] = (cmd, d.get("timestamp"))
        elif role == "toolResult" and m.get("toolCallId") in calls:
            cmd, ts = calls.pop(m["toolCallId"])
            _emit_invocations(harness, sid, cwd, ts, cmd, _result_text(c), bool(m.get("isError")), f)

def pi_like(harness, pattern):
    for f in glob.glob(pattern, recursive=True):
        try:
            _scan_pi_file(harness, f)
        except Exception as e:
            print(f"WARN {f}: {e}", file=sys.stderr)

CODEX_CALLS = ("custom_tool_call", "function_call", "local_shell_call")
CODEX_OUTS = ("custom_tool_call_output", "function_call_output")

def _codex_call_text(p):
    txt = p.get("input") or p.get("arguments") or json.dumps(p.get("action", ""))
    if not (isinstance(txt, str) and ("spk" in txt or "specodelic" in txt)):
        return None
    return txt.replace("\\n", "\n").replace('\\"', '"')

def _codex_output_text(o):
    return o if isinstance(o, str) else _result_text(o)

def _scan_codex_file(f):
    cwd = sid = None
    calls = {}
    for d in _records(f):
        p = d.get("payload") or {}
        if d.get("type") == "session_meta":
            cwd, sid = p.get("cwd"), p.get("id")
        t = p.get("type")
        if t in CODEX_CALLS:
            txt = _codex_call_text(p)
            if txt:
                calls[p.get("call_id")] = (txt, d.get("timestamp"))
        elif t in CODEX_OUTS and p.get("call_id") in calls:
            cmd, ts = calls.pop(p["call_id"])
            out = _codex_output_text(p.get("output"))
            ex = EXIT.findall(out)
            _emit_invocations("codex", sid, cwd, ts, cmd, out, bool(ex and ex[-1] != "0"), f)

def codex():
    for f in glob.glob(f"{HOME}/.codex/sessions/**/*.jsonl", recursive=True):
        _scan_codex_file(f)

pi_like("pi", f"{HOME}/.pi/agent/sessions/**/*.jsonl")
pi_like("omp", f"{HOME}/.omp/agent/sessions/**/*.jsonl")
codex()
