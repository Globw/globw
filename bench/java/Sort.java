// Sorting: 2,000,000 pseudo-random integers (a linear congruential generator), sorted
// with the standard library's sort, then an order-dependent checksum.
import java.util.Arrays;

public class Sort {
    public static void main(String[] args) {
        long[] a = new long[2000000];
        long x = 42;
        for (int i = 0; i < 2000000; i++) {
            x = (x * 1103515245L + 12345) % 2147483648L;
            a[i] = x;
        }
        Arrays.sort(a);
        long c = 0;
        for (long i = 1; i <= 2000000; i++) c = (c + i * (a[(int) i - 1] % 1000003)) % 1000000007;
        System.out.println(c);
    }
}
