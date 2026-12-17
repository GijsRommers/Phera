"""Replay a Stage 13C diagnostic trace. Run in the directory containing NAME.trace."""

import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

sample = sys.argv[1]
trace = Path(sample + ".trace")
metadata = Path("diagnostic/trace.log") if sample == "chirper" else trace
functions, code, reads, lowered = {}, {}, {}, {}
unsupported = defaultdict(set)
for line in metadata.open():
    if line.startswith("D "):
        _, fid, candidate, reason, size, locals_, typed, optional, name = (
            line.strip().split(" ", 8)
        )
        functions[fid] = (
            candidate,
            reason,
            int(size),
            int(locals_),
            typed,
            optional,
            name,
        )
    elif line.startswith("I "):
        _, fid, ip, symbol, inst = line.strip().split(" ", 4)
        code[fid, ip] = (inst.split()[0], symbol, inst)
    elif line.startswith("R "):
        _, fid, ip, regs = line.split(" ", 3)
        reads[fid, ip] = set(map(int, re.findall(r"\d+", regs)))
    elif line.startswith("U "):
        _, fid, ip = line.split()
        unsupported[fid].add(ip)
    elif line.startswith("T "):
        _, fid, ip, op = line.split()
        lowered[fid, ip] = op

events = []
counts, fast, freq, reasons, blockers, natives = (Counter() for _ in range(6))
entries = handlers = 0
quiet = set()
for line in trace.open():
    if line.startswith("O "):
        _, fid, ip, guarded = line.split()
        key = fid, ip
        op, symbol, _ = code[key]
        candidate, reason, *_ = functions[fid]
        counts[fid] += 1
        reasons[reason, candidate] += 1
        freq[op] += 1
        if ip in unsupported[fid]:
            blockers[op] += 1
        if op == "CallNativeDirect":
            natives[symbol] += 1
        events.append(key if guarded == "0" else None)
    elif (
        line.startswith("Q true")
        and events
        and events[-1]
        and code[events[-1]][0] == "CallNativeDirect"
    ):
        quiet.add(len(events) - 1)
    elif line.startswith(("P ", "X\n", "E ", "H ")):
        handlers += line.startswith("H ")
        entries += line.startswith("E ")
        events.append(None)
    elif line.startswith("F "):
        fast[line.split()[1]] += 1
total = counts.total()
print(
    sample,
    total,
    "Tier 1,",
    entries,
    "FastVm entries,",
    fast.total(),
    "FastOp dispatches",
    fast,
)
print("handlers", handlers, "quiet direct lean", len(quiet))
print("classification", reasons)
print("unsupported", blockers)
mapped = Counter()
for key in events:
    if key:
        kind = functions[key[0]][1]
        mapped[
            "hard exclusion"
            if kind not in ("dirty-loop", "no-loop-or-clean-recursion", "eligible")
            else "mapped"
            if key in lowered
            else "pruned or fused"
        ] += 1
print("forced lowering", mapped)
print("opcodes", freq)
print("native", natives)
print("top 40", sum(n for _, n in counts.most_common(40)))
for fid, n in counts.most_common(40):
    candidate, reason, size, locals_, typed, optional, name = functions[fid]
    traits = (" T" if typed != "0" else "") + (" O" if optional == "true" else "")
    ops = sorted({code[fid, ip][0] for ip in unsupported[fid]})
    print(f"| {name} | {n} | {reason}{traits} | {size} | {', '.join(ops)} |")

# Layered, optimistic design envelopes. Every guard is assumed to hit.
core = {
    "Move",
    "Clear",
    "Jump",
    "LoadConst",
    "AssignTake",
    "FetchThis",
    "JumpIfNot",
    "ClearSet",
    "Binary",
    "BinaryBranch",
    "LoadInt",
    "LoadBool",
    "JumpIf",
    "Cast",
    "JumpIfNotNull",
    "Assign",
    "BinaryBranchIf",
    "LoadNull",
    "AssignOp",
    "BinaryIntBranch",
    "IncDecLocal",
    "BinaryInt",
    "JumpIfNull",
    "AssignOpTake",
    "AssignConst",
    "BinaryIntBranchIf",
    "Unary",
    "AppendLocal",
    "IncLocalJump",
}
reads_and_guards = {
    "GuardBuiltin",
    "Fetch",
    "FetchProp",
    "FetchIndex",
    "BuiltinUnary",
    "NamespacedBuiltin",
    "ArrayKeyExists",
    "InstanceOf",
    "InstanceOfBranch",
    "InstanceOfBranchIf",
    "FetchNamedClassConstant",
    "FetchClassName",
    "InLiteralArray",
    "ReceiveDefault",
    "CheckType",
}
for label, allowed in [
    ("core", core),
    ("reads", core | reads_and_guards),
    ("frame", core | reads_and_guards | {"CallNativeDirect"}),
    ("frame-ref", core | reads_and_guards | {"CallNativeDirect", "MakeReference"}),
    ("linked", core | reads_and_guards | {"CallNativeDirect"}),
    ("linked-ref", core | reads_and_guards | {"CallNativeDirect", "MakeReference"}),
    ("lean", core | reads_and_guards | {"CallNativeDirect"}),
    ("native", core | reads_and_guards | {"CallNativeDirect"}),
    ("reference", core | reads_and_guards | {"CallNativeDirect", "MakeReference"}),
]:
    effects = {}
    for key, (op, symbol, inst) in code.items():
        if op not in allowed or functions[key[0]][1] in {
            "generator",
            "reference",
            "arguments",
            "length",
            "registers",
        }:
            continue
        write = set(map(int, re.findall(r"(?:dst|local): r(\d+)", inst)))
        if op in ("Clear", "ClearSet"):
            write.update(map(int, re.findall(r"r(\d+)", inst)))
        if op in ("AssignTake", "AssignOpTake"):
            write.update(map(int, re.findall(r"src: r(\d+)", inst)))
        if op in ("MakeReference", "CallNativeDirect"):
            write.update(reads[key])
        effects[key] = reads[key], write
    runs = []
    sites = defaultdict(list)
    bridges = []
    start = None
    owner, length, live, dirty = None, 0, set(), set()
    for index, key in enumerate(events + [None]):
        if (
            label in ("lean", "linked", "linked-ref", "frame", "frame-ref")
            and key
            and code[key][0] == "CallNativeDirect"
            and index not in quiet
        ):
            key = None
        if key not in effects or key[0] != owner:
            if length:
                runs.append((length, live, dirty))
                sites[start].append((length, live, dirty, bridges))
                bridges = []
            owner, length, live, dirty = None, 0, set(), set()
        if key in effects:
            if (
                label.startswith("frame")
                and not length
                and index
                and events[index - 1]
                and key[1] != "0"
            ):
                continue
            if (
                label.startswith("linked")
                and not length
                and index
                and events[index - 1]
                and key[1] != "0"
                and code[events[index - 1]][0]
                not in {
                    "Call",
                    "CallDirect",
                    "CallMethod",
                    "InitStaticCall",
                    "InitMethodCall",
                    "InitCall",
                    "CallNativeDirect",
                    "InitDynamicCall",
                    "DynamicMethodCall",
                }
            ):
                continue
            if not length:
                start = key
            if code[key][0] == "CallNativeDirect":
                bridges.append((reads[key], effects[key][1] - reads[key]))
            owner = key[0]
            length += 1
            r, w = effects[key]
            live.update(r - dirty)
            dirty.update(w)
    for minimum in (1, 8, 12, 16, 24, 32, 48, 64):
        spans = [s for s in runs if s[0] >= minimum]
        if not spans:
            continue
        count = len(spans)
        ops = sum(n for n, _, _ in spans)
        ins = sum(len(r) for _, r, _ in spans)
        outs = sum(len(w) for _, _, w in spans)
        print(
            f"{label:10} {minimum:2} {count:6} {ops:7} {ops / total:7.2%} {ops / count:6.2f} {ins / count:5.2f} {outs / count:5.2f}"
        )
        if (
            sample == "chirper"
            and minimum in (16, 32)
            and label in ("lean", "native", "reference", "linked", "linked-ref")
        ):
            with open(f"{label}-{minimum}.masks", "w") as file:
                for _, r, w in spans:
                    print(sum(1 << x for x in r), sum(1 << x for x in w), file=file)

    if label in ("frame", "frame-ref", "linked", "linked-ref"):
        # Permit occasional short exits while charging every visit.
        for limit in (5, 10, 25, 50):
            visits = [
                n
                for group in sites.values()
                if 100 * sum(s[0] < 16 for s in group) <= limit * len(group)
                for n, *_ in group
            ]
            if visits:
                print(
                    "early",
                    label,
                    limit,
                    len(visits),
                    sum(visits),
                    round(100 * sum(visits) / total, 2),
                    sum(n < 16 for n in visits),
                )
        for minimum, tolerance in [
            (8, 0),
            (12, 0),
            (16, 0),
            (24, 0),
            (32, 0),
            (16, 10),
        ]:
            policy = "early" if tolerance else "site"
            # One policy per static entry. Count all executions, including misses.
            kept = [
                v
                for v in sites.values()
                if 100 * sum(s[0] < minimum for s in v) <= tolerance * len(v)
            ]
            chosen = [s for group in kept for s in group]
            if not chosen:
                continue
            ops = sum(n for n, *_ in chosen)
            transitions = []
            calls = 0
            for n, r, w, bridges in chosen:
                transitions.append((r, w))
                transitions.extend(bridges)
                calls += len(bridges)
            if sample == "chirper" and label == "linked" and minimum in (8, 12, 16):
                print(
                    "lengths", minimum, Counter(min(n // 4, 8) * 4 for n, *_ in chosen)
                )
            if minimum == 16 and sample == "chirper":
                for key, group in sites.items():
                    if len(group) >= 100 and 100 * sum(
                        s[0] < minimum for s in group
                    ) <= tolerance * len(group):
                        print(
                            "region",
                            policy,
                            label,
                            functions[key[0]][6],
                            key[1],
                            len(group),
                            sum(s[0] for s in group),
                            min(s[0] for s in group),
                            max(s[0] for s in group),
                        )
            print(
                "site" if not tolerance else "site-10pct",
                label,
                minimum,
                len(kept),
                len(chosen),
                ops,
                round(100 * ops / total, 2),
                calls,
                sum(len(r) for _, r, _, _ in chosen),
                sum(len(w) for _, _, w, _ in chosen),
            )
            if sample == "chirper" and minimum in (8, 12, 16, 32):
                with open(f"{policy}-{label}-{minimum}.masks", "w") as file:
                    for r, w in transitions:
                        print(sum(1 << x for x in r), sum(1 << x for x in w), file=file)
