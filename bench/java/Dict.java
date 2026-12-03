// Hash maps: 1,000,000 updates on 200,003 int keys, then 500,000 on 5,000 string keys.
import java.util.HashMap;

public class Dict {
    public static void main(String[] a) {
        HashMap<Long, Long> d = new HashMap<>();
        HashMap<String, Long> words = new HashMap<>();
        for (long i = 1; i <= 1000000; i++) {
            long k = (i * 7919) % 200003;
            Long v = d.get(k);
            if (v != null) d.put(k, v + i);
            else d.put(k, i);
        }
        for (long i = 1; i <= 500000; i++) {
            String w = "w" + ((i * 31) % 5000);
            words.put(w, words.getOrDefault(w, 0L) + i % 10);
        }
        long s = 0;
        for (long k = 0; k <= 200002; k++) s += d.getOrDefault(k, 0L) % 1000;
        for (long i = 0; i < 5000; i++) s += words.get("w" + i) * (i % 7);
        System.out.println(s * 1000000 + d.size() + words.size());
    }
}
