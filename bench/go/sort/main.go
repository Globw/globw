// Sorting: 2,000,000 pseudo-random integers (a linear congruential generator), sorted
// with the standard library's sort, then an order-dependent checksum.
package main

import (
	"fmt"
	"slices"
)

func main() {
	a := []int64{}
	x := int64(42)
	for i := 0; i < 2000000; i++ {
		x = (x*1103515245 + 12345) % 2147483648
		a = append(a, x)
	}
	slices.Sort(a)
	var c int64
	for i := int64(1); i <= 2000000; i++ {
		c = (c + i*(a[i-1]%1000003)) % 1000000007
	}
	fmt.Println(c)
}
