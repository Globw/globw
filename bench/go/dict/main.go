// Hash maps: 1,000,000 updates on 200,003 int keys, then 500,000 on 5,000 string keys.
package main

import (
	"fmt"
	"strconv"
)

func main() {
	d := map[int64]int64{}
	words := map[string]int64{}
	for i := int64(1); i <= 1000000; i++ {
		k := (i * 7919) % 200003
		if v, ok := d[k]; ok {
			d[k] = v + i
		} else {
			d[k] = i
		}
	}
	for i := int64(1); i <= 500000; i++ {
		w := "w" + strconv.FormatInt((i*31)%5000, 10)
		words[w] = words[w] + i%10
	}
	var s int64
	for k := int64(0); k <= 200002; k++ {
		s += d[k] % 1000
	}
	for i := int64(0); i < 5000; i++ {
		s += words["w"+strconv.FormatInt(i, 10)] * (i % 7)
	}
	fmt.Println(s*1000000 + int64(len(d)) + int64(len(words)))
}
