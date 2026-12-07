# Kingdom widen: elif lowers to nested if under els
def grade(n: int) -> int:
    if n >= 90:
        return 1
    elif n >= 60:
        return 2
    else:
        return 3

def main():
    print(grade(75))