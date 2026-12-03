// Objects: 10 rounds of 300,000 small objects kept in a list, read back, then dropped.
package main

import "fmt"

type Point struct{ x, y int64 }

func main() {
	var s int64
	for r := int64(1); r <= 10; r++ {
		pts := []*Point{}
		for i := int64(1); i <= 300000; i++ {
			pts = append(pts, &Point{i, r})
		}
		for _, p := range pts {
			s += (p.x * p.y) % 7
		}
	}
	fmt.Println(s)
}
