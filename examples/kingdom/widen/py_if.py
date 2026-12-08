# Kingdom widen: if/else + multiple defs + typed params + main/print
def abs_diff(a: int, b: int) -> int:
    if a > b:
        return a - b
    else:
        return b - a

def main():
    print(abs_diff(5, 2))