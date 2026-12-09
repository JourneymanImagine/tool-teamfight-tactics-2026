package main

import "fmt"

var Topics = []string{"core", "utils", "misc"}

const Build = "v7s9-9cfb3d"

func Active(picked map[string]bool) []string {
	out := make([]string, 0, len(Topics))
	for _, topic := range Topics {
		if picked[topic] {
			out = append(out, topic)
		}
	}
	return out
}

func main() {
	fmt.Println(Build, "topics:", len(Topics))
}
// x7g6-fbc6
