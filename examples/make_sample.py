"""Writes sample_transactions.csv: 60 made-up wallets, 12 of them run by one script.

The addresses and transactions are invented. Nothing here comes from a real chain.
"""
import csv
import random
from datetime import datetime, timedelta, timezone
from pathlib import Path

random.seed(7)
START = datetime(2026, 1, 1, tzinfo=timezone.utc)
rows = []


def address(kind, n):
    return "0x" + f"{kind}{n:04d}".encode().hex().ljust(40, "0")[:40]


def add(when, sender, to, value, call):
    rows.append([f"0x{len(rows):064x}", when, sender, to, round(value, 5), str(call).lower()])


shops = [address("app", n) for n in range(15)]
popular = address("dex", 0)

# 48 ordinary people: different funders, days, gaps and favourite apps.
for n in range(48):
    me = address("person", n)
    now = START + timedelta(days=random.uniform(0, 10))
    add(now, address("friend", n), me, random.uniform(0.05, 3), False)
    favourites = random.sample(shops, random.randint(2, 5))
    for _ in range(random.randint(5, 25)):
        now += timedelta(seconds=random.expovariate(1 / 250_000) + 20)
        add(now, me, random.choice(favourites + [popular]), random.uniform(0, 0.4), True)

# 12 wallets run by one script: one funder, the same three apps, a fixed gap.
boss = address("boss", 0)
begin = START + timedelta(days=30)
for n in range(12):
    me = address("ring", n)
    add(begin + timedelta(seconds=n * 4), boss, me, 0.02, False)
    for step in range(15):
        add(begin + timedelta(seconds=600 + step * 300 + n * 3), me, shops[step % 3], 0.001, True)

rows.sort(key=lambda r: r[1])
with open(Path(__file__).with_name("sample_transactions.csv"), "w", newline="") as f:
    out = csv.writer(f, lineterminator="\n")
    out.writerow(["tx_hash", "block_time", "from_address", "to_address", "value_eth", "is_contract_call"])
    for r in rows:
        r[1] = r[1].strftime("%Y-%m-%dT%H:%M:%SZ")
        out.writerow(r)
print(len(rows), "transactions")
