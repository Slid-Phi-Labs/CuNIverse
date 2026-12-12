# Correct rewrite of law.cuni — must PASS cuni prove.
def fee_cents(amount_cents: int) -> int:
    if amount_cents <= 0:
        return 0
    if amount_cents <= 10000:
        return (amount_cents * 1) // 100 + 25
    if amount_cents <= 100000:
        return (amount_cents * 1) // 200 + 25
    return (amount_cents * 1) // 400 + 25


print(fee_cents(0))
print(fee_cents(9999))
print(fee_cents(10000))
print(fee_cents(100000))
print(fee_cents(100001))
print(fee_cents(100000000))
