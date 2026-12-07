function grade(n) {
  if (n >= 90) {
    return 1;
  } else if (n >= 60) {
    return 2;
  } else {
    return 3;
  }
}

function main() {
  say(grade(75));
}