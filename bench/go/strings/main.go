// Strings: build 300,000 short strings, join them, upper-case, split, measure; 10 rounds.
package main

import (
	"fmt"
	"strconv"
	"strings"
)

func main() {
	var total, hits int64
	for r := int64(1); r <= 10; r++ {
		parts := []string{}
		for i := int64(1); i <= 300000; i++ {
			parts = append(parts, "k"+strconv.FormatInt((i*r)%1000, 10))
		}
		joined := strings.Join(parts, ",")
		pieces := strings.Split(strings.ToUpper(joined), ",")
		for _, p := range pieces {
			total += int64(len(p))
			if p == "K7" {
				hits++
			}
		}
	}
	fmt.Println(total*1000000 + hits)
}
