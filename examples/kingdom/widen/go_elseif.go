package main

func grade(n int) int {
	if n >= 90 {
		return 1
	} else if n >= 60 {
		return 2
	} else {
		return 3
	}
}

func main() {
	say(grade(75))
}