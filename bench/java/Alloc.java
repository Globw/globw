// Objects: 10 rounds of 300,000 small objects kept in a list, read back, then dropped.
import java.util.ArrayList;
import java.util.List;

public class Alloc {
    static final class Point {
        final long x, y;
        Point(long x, long y) { this.x = x; this.y = y; }
    }

    public static void main(String[] a) {
        long s = 0;
        for (long r = 1; r <= 10; r++) {
            List<Point> pts = new ArrayList<>();
            for (long i = 1; i <= 300000; i++) pts.add(new Point(i, r));
            for (Point p : pts) s += (p.x * p.y) % 7;
        }
        System.out.println(s);
    }
}
