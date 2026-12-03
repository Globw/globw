// Strings: build 300,000 short strings, join them, upper-case, split, measure; 10 rounds.
import java.util.ArrayList;
import java.util.List;

public class Strings {
    public static void main(String[] a) {
        long total = 0, hits = 0;
        for (long r = 1; r <= 10; r++) {
            List<String> parts = new ArrayList<>();
            for (long i = 1; i <= 300000; i++) parts.add("k" + ((i * r) % 1000));
            String joined = String.join(",", parts);
            String[] pieces = joined.toUpperCase().split(",", -1);
            for (String p : pieces) {
                total += p.length();
                if (p.equals("K7")) hits++;
            }
        }
        System.out.println(total * 1000000 + hits);
    }
}
