"""Keempat engine dipakai satu per satu lewat ctypes, tanpa simulator.
Pakai: python engines.py <folder berisi libhsl_*.so / hsl_*.dll>"""
import ctypes, json, pathlib, sys

LIBDIR = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "target/release").resolve()

def engine(name):
    file = f"hsl_{name}.dll" if sys.platform == "win32" else f"libhsl_{name}.{'dylib' if sys.platform == 'darwin' else 'so'}"
    lib = ctypes.CDLL(str(LIBDIR / file))
    call, free = getattr(lib, f"hsl_{name}_call"), getattr(lib, f"hsl_{name}_free")
    call.argtypes, call.restype = [ctypes.c_char_p], ctypes.c_void_p
    free.argtypes = [ctypes.c_void_p]
    def run(**request):
        ptr = call(json.dumps(request).encode())
        try:
            res = json.loads(ctypes.string_at(ptr).decode())
        finally:
            free(ptr)
        if not res["ok"]:
            raise RuntimeError(res["error"])
        return res["result"]
    return run

npc, love, moral, events = map(engine, ["npc", "love", "moral", "events"])

# NPC: pengalaman -> memori -> keputusan
mind = npc(op="new_mind", id=1, seed=7)
mind = npc(op="experience", mind=mind, tick=1, kind="insult_received", about=2, valence=-0.9, intensity=0.8, origin="game:quest-1")["mind"]
blank = {"gains": {}, "traits": {}, "moods": {}, "goal": "", "affinity": 0.0, "moral": 0.0, "base": 0.0}
decision = npc(op="decide", mind=mind, tick=2, seed=3, candidates=[
    {**blank, "action": "chat", "target": 2, "gains": {"social": 0.5}},
    {**blank, "action": "rest", "target": None, "gains": {"energy": 0.3}},
])["decision"]
print("NPC    :", [(r["action"], round(r["total"], 2)) for r in decision["ranked"]])

bond = love(op="new_bond", **{"from": 1}, to=2, context="acquaintance", tick=0)
temper = {"extraversion": 0.5, "agreeableness": 0.6, "neuroticism": 0.7, "openness": 0.5}
out = love(op="apply", bond=bond, stimulus="insulted", intensity=1.0, temperament=temper, tick=2, origin="game:quest-1")
print("Love   :", out["love_type"], "warmth", round(out["warmth"], 2), "resentment", round(out["bond"]["resentment"], 2))

values = dict(empathy=0.8, honesty=0.7, fairness=0.7, loyalty=0.6, responsibility=0.6, principle=0.7)
act = dict(name="insult", harm=0.7, deception=0, unfairness=0.2, betrayal=0.1, neglect=0, care=0)
verdict = moral(op="evaluate", values=values, act=act, norms=moral(op="standard_norms"),
                situation=dict(need=0.0, provocation=0.8, closeness=-0.2, witnesses=2))
print("Moral  :", round(verdict["score"], 2), verdict["conflicts"])

state = dict(next_uid=0, active=[], pending=[], cooldown={})
seed, seen = "99", []
for tick in range(6, 2400, 6):
    r = events(op="step", defs=events(op="default_defs"), state=state, seed=int(seed), tick=tick, subjects=[],
               world=dict(day=tick // 24, rainfall=0.8, avg_mood=0.3, avg_trust=0.5, unemployment=0.1, price_index=1.0, business_cash=1.0))
    state, seed = r["state"], r["seed"]
    seen += [f'{e["def"]}<-{e["cause"]["kind"]}' for e in r["fired"]]
    if int(seed) >= 2**63:  # seed u64 -> rentang i64 milik API
        seed = int(seed) % 2**63
print("Events :", sorted(set(seen)))
