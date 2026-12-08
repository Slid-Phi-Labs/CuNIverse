function abs_diff(a, b) {
  if (a > b) {
    return a - b;
  } else {
    return b - a;
  }
}

function main() {
  let x = abs_diff(5, 2);
  say(x);
}